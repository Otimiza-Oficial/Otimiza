// O aviso de versão nova dentro do programa, para quem não está no Discord. O programa PERGUNTA ao GitHub (não
// há porta aberta para ser avisado). A comparação é pura e testável; a consulta é separada, para o teste da
// regra não depender de rede.

use serde::Serialize;

const REPOSITORIO: &str = "Otimiza-Oficial/Otimiza";

/// Curto: acontece na abertura, e internet ruim não pode prender o cliente esperando um aviso que não pediu.
const TIMEOUT_SEGUNDOS: u64 = 10;

/// Três variantes, não um bool: "não sei" (consulta falhou ou ilegível) não pode virar "está tudo em dia".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(specta::Type))]
#[cfg_attr(test, serde(rename = "ComparacaoDeVersao"))]
pub enum Comparacao {
    /// Instalada igual ou MAIOR (compilação local).
    NaoHaNova,
    HaVersaoNova,
    NaoSei,
}

/// Aceita o prefixo `v`. Vazia ou com pedaço não numérico é `None`, que vira `NaoSei`.
fn normalizar(versao: &str) -> Option<Vec<u32>> {
    let sem_prefixo = versao.trim().trim_start_matches(['v', 'V']);

    if sem_prefixo.is_empty() {
        return None;
    }

    let partes: Vec<u32> = sem_prefixo
        .split('.')
        .map(|pedaco| pedaco.trim().parse::<u32>())
        .collect::<Result<_, _>>()
        .ok()?;

    if partes.is_empty() {
        None
    } else {
        Some(partes)
    }
}

/// PELO VALOR: como texto, "1.10.0" viria antes de "1.9.0", e o aviso pararia justo na 1.10.
pub fn comparar(instalada: &str, publicada: &str) -> Comparacao {
    let (Some(mut numeros_instalada), Some(mut numeros_publicada)) =
        (normalizar(instalada), normalizar(publicada))
    else {
        return Comparacao::NaoSei;
    };

    // "1.5" contra "1.5.0": completa com zero, para a ausência não ser lida como menor.
    let tamanho = numeros_instalada.len().max(numeros_publicada.len());
    numeros_instalada.resize(tamanho, 0);
    numeros_publicada.resize(tamanho, 0);

    if numeros_publicada > numeros_instalada {
        Comparacao::HaVersaoNova
    } else {
        Comparacao::NaoHaNova
    }
}

/// A Nova Geração recomeça em "1.0" para o cliente, mas o número interno continua subindo (4.0.0): o aviso de
/// atualização, o instalador e o histórico do desfazer da 3.x dependem de a versão nunca descer.
const DESLOCAMENTO_DA_NOVA_GERACAO: u32 = 3;

/// O lançamento oficial (1/12/2026) recomeça a contagem em "1.0.0", depois da 1.0.15 (4.0.15). Pelo mesmo motivo o
/// número interno sobe para 5.0.0 em vez de descer: quem tem a 4.0.15 continua sendo avisado da 5.0.1.
const MAIOR_DO_LANCAMENTO: u32 = 5;
const DESLOCAMENTO_DO_LANCAMENTO: u32 = 4;

/// "4.0.0" → "1.0", "4.1.2" → "1.1.2"; do lançamento em diante sempre com três partes: "5.0.0" → "1.0.0", "5.0.1" →
/// "1.0.1". A tag `v1.0.0` do lançamento já é o número exibido e sai "1.0.0", como o nome do release (a linha 1.x
/// antiga nunca volta a ser a mais nova). Da 3.x para trás, o número que o cliente conheceu. Ilegível é `None`, nunca
/// um número inventado.
pub fn de_exibicao(versao: &str) -> Option<String> {
    let partes = normalizar(versao)?;
    let maior = partes[0];
    let menor = partes.get(1).copied().unwrap_or(0);
    let correcao = partes.get(2).copied().unwrap_or(0);

    if maior >= MAIOR_DO_LANCAMENTO {
        return Some(format!("{}.{menor}.{correcao}", maior - DESLOCAMENTO_DO_LANCAMENTO));
    }
    if maior == 1 {
        return Some(format!("1.{menor}.{correcao}"));
    }

    let exibida_maior = if maior > DESLOCAMENTO_DA_NOVA_GERACAO {
        maior - DESLOCAMENTO_DA_NOVA_GERACAO
    } else {
        maior
    };

    Some(if correcao == 0 {
        format!("{exibida_maior}.{menor}")
    } else {
        format!("{exibida_maior}.{menor}.{correcao}")
    })
}

/// A versão deste executável como o cliente a vê.
pub fn versao_de_exibicao() -> String {
    let interna = env!("CARGO_PKG_VERSION");
    de_exibicao(interna).unwrap_or_else(|| interna.to_string())
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(specta::Type))]
pub struct UltimaVersao {
    pub versao: String,
    pub pagina: Option<String>,
}

/// `None` quando falha: falha de rede é silêncio, não "está tudo em dia". Anônima, sem servidor nosso no meio.
pub async fn consultar_ultima() -> Option<UltimaVersao> {
    let url = format!("https://api.github.com/repos/{REPOSITORIO}/releases/latest");

    let cliente = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(TIMEOUT_SEGUNDOS))
        // O GitHub exige User-Agent em toda chamada; sem ele a resposta é 403.
        .user_agent(concat!("Otimiza/", env!("CARGO_PKG_VERSION")))
        .build()
        .ok()?;

    let resposta = cliente
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .ok()?;

    if !resposta.status().is_success() {
        return None;
    }

    let corpo: serde_json::Value = resposta.json().await.ok()?;
    let versao = corpo.get("tag_name").and_then(|v| v.as_str())?.trim();

    if versao.is_empty() {
        return None;
    }

    Some(UltimaVersao {
        versao: versao.to_string(),
        pagina: corpo
            .get("html_url")
            .and_then(|v| v.as_str())
            .and_then(pagina_confiavel),
    })
}

/// **Pura.** O botão "Ver a versão nova" abre este endereço no navegador: só passa a página de versão do próprio
/// repositório, por `https`. Resposta adulterada no caminho (proxy, DNS) não vira link para outro site.
fn pagina_confiavel(url: &str) -> Option<String> {
    let url = url.trim();
    let prefixo = format!("https://github.com/{REPOSITORIO}/releases/");
    (url.starts_with(&prefixo) && !url.contains(['"', '<', '>', ' ', '\\'])).then(|| url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_avisa_quando_a_publicada_e_maior() {
        assert_eq!(comparar("1.5.0", "1.5.0"), Comparacao::NaoHaNova);
        assert_eq!(comparar("1.5.0", "1.6.0"), Comparacao::HaVersaoNova);
        assert_eq!(comparar("1.5.0", "v1.6.0"), Comparacao::HaVersaoNova);

        assert_eq!(comparar("1.9.0", "1.10.0"), Comparacao::HaVersaoNova);

        assert_eq!(comparar("1.6.0", "1.5.0"), Comparacao::NaoHaNova);
    }

    #[test]
    fn a_nova_geracao_aparece_como_1_0_e_o_passado_fica_igual() {
        assert_eq!(de_exibicao("4.0.0").as_deref(), Some("1.0"));
        assert_eq!(de_exibicao("v4.1.2").as_deref(), Some("1.1.2"));
        assert_eq!(de_exibicao("5.3.0").as_deref(), Some("1.3.0"));
        assert_eq!(de_exibicao("3.6.0").as_deref(), Some("3.6"));
        assert_eq!(de_exibicao("sei lá"), None);
    }

    #[test]
    fn o_lancamento_aparece_como_1_0_0() {
        assert_eq!(de_exibicao("5.0.0").as_deref(), Some("1.0.0"));
        assert_eq!(de_exibicao("v5.0.1").as_deref(), Some("1.0.1"));
        assert_eq!(de_exibicao("5.1.0").as_deref(), Some("1.1.0"));
        assert_eq!(de_exibicao("6.0.0").as_deref(), Some("2.0.0"));
        // A tag do lançamento.
        assert_eq!(de_exibicao("v1.0.0").as_deref(), Some("1.0.0"));
        // A 1.0.15 instalada continua se vendo como 1.0.15.
        assert_eq!(de_exibicao("4.0.15").as_deref(), Some("1.0.15"));
    }

    /// O lançamento sai com a tag `v1.0.0` e o executável 5.0.0. Ninguém pode ver aviso falso por ela, e quem está na
    /// 1.0.14/1.0.15 (4.0.x) ou no lançamento (5.0.0) tem que ser avisado da próxima, que sai com a tag `v5.0.1`.
    #[test]
    fn o_lancamento_nao_corta_o_aviso_de_ninguem() {
        for instalada in ["4.0.14", "4.0.15", "5.0.0"] {
            assert_eq!(comparar(instalada, "v1.0.0"), Comparacao::NaoHaNova, "{instalada}");
            assert_eq!(comparar(instalada, "v5.0.1"), Comparacao::HaVersaoNova, "{instalada}");
        }
        assert_eq!(comparar("4.0.15", "5.0.0"), Comparacao::HaVersaoNova);
    }

    /// O número interno da Nova Geração tem que ser maior que o da 3.x, senão quem está na 3.6 nunca é avisado.
    #[test]
    fn a_nova_geracao_e_atualizacao_para_quem_esta_na_3() {
        assert_eq!(comparar("3.6.0", "4.0.0"), Comparacao::HaVersaoNova);
    }

    #[test]
    fn so_abre_a_pagina_de_versao_do_proprio_repositorio() {
        assert!(pagina_confiavel("https://github.com/Otimiza-Oficial/Otimiza/releases/tag/v4.0.16").is_some());
        assert!(pagina_confiavel("http://github.com/Otimiza-Oficial/Otimiza/releases/tag/v4.0.16").is_none());
        assert!(pagina_confiavel("https://github.com/outro/Otimiza/releases/tag/v4.0.16").is_none());
        assert!(pagina_confiavel("https://github.com.mal.com/Otimiza-Oficial/Otimiza/releases/").is_none());
        assert!(pagina_confiavel("javascript:alert(1)").is_none());
    }

    #[test]
    fn resposta_ilegivel_nao_vira_ha_versao_nova() {
        assert_eq!(comparar("1.5.0", ""), Comparacao::NaoSei);
        assert_eq!(comparar("1.5.0", "sei lá"), Comparacao::NaoSei);
    }
}
