// O site mudou de otimiza-oficial.github.io/Otimiza/ para otimizaoficial.com.br. O endereço antigo continua no ar com o
// mesmo site, e isto leva quem chega por ele à mesma página do novo. Quem tem chave salva ou pagamento em andamento
// neste navegador fica onde está: isso não passa de um endereço para o outro.
(function () {
  var NOVO = "otimizaoficial.com.br";
  var aqui = window.location;
  if (!/^\/Otimiza(\/|$)/i.test(aqui.pathname)) return;
  if (aqui.host !== NOVO) {
    try {
      var guardado = [
        localStorage.getItem("otimiza.painel.licencas"),
        sessionStorage.getItem("otimiza.compra"),
        sessionStorage.getItem("otimiza.compras-anteriores"),
        sessionStorage.getItem("otimiza.tentativa"),
      ];
      for (var i = 0; i < guardado.length; i++) if (guardado[i] && guardado[i] !== "[]" && guardado[i] !== "null") return;
    } catch (e) {}
  }
  aqui.replace("https://" + NOVO + (aqui.pathname.slice("/Otimiza".length) || "/") + aqui.search + aqui.hash);
})();
