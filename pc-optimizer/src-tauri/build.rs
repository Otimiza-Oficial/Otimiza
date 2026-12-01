fn main() {
    // O `tauri_build` embute o ícone no executável, mas não declara os arquivos
    // de ícone como dependência. Sem estas linhas, trocar a logo não reconstrói
    // nada e o programa continua saindo com o ícone antigo.
    println!("cargo:rerun-if-changed=icons");
    println!("cargo:rerun-if-changed=icons/icon.ico");

    // O manifesto vai pelo linker, para TODOS os alvos, e não pelo tauri-build, que só o põe no executável. Os testes
    // que tocam no Tauri (o contrato da interface, `src/contrato.rs`) importam o comctl32 6, e sem o manifesto o
    // binário de teste não abre. O conteúdo é o mesmo que o tauri-build punha: o cliente não vê diferença.
    let mut atributos = tauri_build::Attributes::new();
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let manifesto = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap())
            .join("windows")
            .join("app.manifest");
        println!("cargo:rerun-if-changed=windows/app.manifest");
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifesto.display());
        atributos = atributos.windows_attributes(tauri_build::WindowsAttributes::new_without_app_manifest());
    }

    // O dia da compilação (UTC), para o prazo da primeira conferência online da licença (`licenca_online`, APP-4).
    println!("cargo:rustc-env=OTIMIZA_DATA_DA_COMPILACAO={}", data_de_hoje_utc());

    tauri_build::try_build(atributos).expect("tauri-build falhou")
}

/// "AAAA-MM-DD" de hoje em UTC, sem dependência: dias desde 1970 para o calendário civil (algoritmo de Howard Hinnant).
fn data_de_hoje_utc() -> String {
    let segundos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("relógio antes de 1970")
        .as_secs() as i64;
    let z = segundos.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    let ano = yoe + era * 400 + if mes <= 2 { 1 } else { 0 };
    format!("{:04}-{:02}-{:02}", ano, mes, dia)
}
