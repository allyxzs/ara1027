//! Integration tests: core, API payloads, page and trilingual rule.

use ara1027::{grafico, json, nucleo, web};
use std::collections::BTreeSet;
use std::path::PathBuf;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn demo_is_deterministic_with_12_parcels() {
    assert_eq!(nucleo::demo_json("en"), nucleo::demo_json("en"));
    let parcelas = nucleo::demo_parcelas();
    assert_eq!(parcelas.len(), 12);
    let e = nucleo::estatisticas(&parcelas);
    assert!((e.area_total_ha - 143.1).abs() < 0.001, "{}", e.area_total_ha);
    assert_eq!(e.diversidade_tipos, 6);
    let maior = e.maior.expect("largest parcel");
    assert_eq!(maior.nome, "Chapada Central");
    assert!((maior.area_ha - 24.6).abs() < 0.001);
    assert!(nucleo::demo_json("en").contains("\"date\":\"2026-12-17\""));
    assert!(nucleo::demo_json("en").contains("\"illustrative\":true"));
}

#[test]
fn area_by_type_and_use_sum_to_total() {
    let e = nucleo::estatisticas(&nucleo::demo_parcelas());
    let soma_tipo: f64 = e.area_por_tipo.iter().map(|g| g.area_ha).sum();
    let soma_uso: f64 = e.area_por_uso.iter().map(|g| g.area_ha).sum();
    assert!((soma_tipo - e.area_total_ha).abs() < 0.001);
    assert!((soma_uso - e.area_total_ha).abs() < 0.001);
    assert_eq!(e.area_por_tipo[0].rotulo, "Latosol");
    assert!((e.area_por_tipo[0].area_ha - 53.8).abs() < 0.001);
    assert_eq!(e.area_por_tipo[0].parcelas, 3);
    assert!(e.ph_medio > 5.0 && e.ph_medio < 6.5);
    assert!(e.umidade_media > 0.0 && e.umidade_media < 100.0);
}

#[test]
fn filters_by_type_use_and_texture() {
    let parcelas = nucleo::demo_parcelas();
    let por_tipo = nucleo::filtrar(&parcelas, &nucleo::Filtros::novos(Some("latosol"), None, None));
    assert_eq!(por_tipo.len(), 3);
    let por_uso = nucleo::filtrar(&parcelas, &nucleo::Filtros::novos(None, Some("Coffee"), None));
    assert_eq!(por_uso.len(), 2);
    let por_textura =
        nucleo::filtrar(&parcelas, &nucleo::Filtros::novos(None, None, Some("sandy")));
    assert_eq!(por_textura.len(), 2);
    let combinado = nucleo::filtrar(
        &parcelas,
        &nucleo::Filtros::novos(Some("Latosol"), Some("coffee"), Some("clay")),
    );
    assert_eq!(combinado.len(), 1);
    assert_eq!(combinado[0].nome, "Alto Café");
    let tudo = nucleo::filtrar(
        &parcelas,
        &nucleo::Filtros::novos(Some("all"), Some(""), None),
    );
    assert_eq!(tudo.len(), 12);
    let nada = nucleo::filtrar(&parcelas, &nucleo::Filtros::novos(Some("Vertisol"), None, None));
    assert!(nada.is_empty());
    let e = nucleo::estatisticas(&nada);
    assert_eq!(e.total, 0);
    assert!(e.maior.is_none());
}

#[test]
fn parcel_card_lookup() {
    let parcelas = nucleo::demo_parcelas();
    let ficha = nucleo::ficha(&parcelas, "brejo").expect("ficha do Brejo");
    assert_eq!(ficha.tipo, "Gleysol");
    assert_eq!(ficha.textura, "clay");
    assert_eq!((ficha.linha, ficha.coluna), (2, 1));
    assert!(nucleo::ficha(&parcelas, "inexistente").is_none());
}

#[test]
fn parses_example_file_and_portuguese_fields() {
    let texto = std::fs::read_to_string(raiz().join("exemplo/parcelas.json")).unwrap();
    let parcelas = nucleo::parse_parcelas(&texto).unwrap();
    assert_eq!(parcelas.len(), 12);
    assert_eq!(
        nucleo::estatisticas(&parcelas).area_total_ha,
        nucleo::estatisticas(&nucleo::demo_parcelas()).area_total_ha
    );
    let pt = r#"{"parcelas":[{"nome":"Sítio Um","tipo":"Latossolo","textura":"argilosa","uso":"café","area_ha":3.5,"linha":0,"coluna":1,"ph":5.5,"umidade":60}]}"#;
    let p = nucleo::parse_parcelas(pt).unwrap();
    assert_eq!(p[0].nome, "Sítio Um");
    assert_eq!(p[0].coluna, 1);
    let bare = r#"[{"name":"A","soil_type":"Neosol","texture":"sandy","land_use":"fallow","area_ha":1,"row":0,"col":0}]"#;
    assert_eq!(nucleo::parse_parcelas(bare).unwrap().len(), 1);
}

#[test]
fn rejects_invalid_parcels() {
    let base = |area: &str, ph: &str, umidade: &str| {
        format!(
            r#"[{{"name":"A","soil_type":"Neosol","texture":"sandy","land_use":"fallow","area_ha":{area},"row":0,"col":0,"ph":{ph},"moisture":{umidade}}}]"#
        )
    };
    assert!(nucleo::parse_parcelas(&base("0", "5.5", "50")).is_err());
    assert!(nucleo::parse_parcelas(&base("1", "15", "50")).is_err());
    assert!(nucleo::parse_parcelas(&base("1", "5.5", "101")).is_err());
    assert!(nucleo::parse_parcelas("[]").is_err());
    assert!(nucleo::parse_parcelas("{}").is_err());
    assert!(nucleo::parse_parcelas("not json").is_err());
    assert!(nucleo::parse_parcelas(
        r#"[{"name":"A","soil_type":"Neosol","texture":"sandy","land_use":"fallow","area_ha":1,"row":-1,"col":0}]"#
    )
    .is_err());
}

#[test]
fn json_parser_handles_nesting_and_escapes() {
    let v = json::parse(r#"{"a":[1,2.5,true,null,"xé \"y\""],"b":{"c":"d"}}"#).unwrap();
    assert_eq!(v.get("b").and_then(|b| b.get("c")).and_then(|c| c.texto()), Some("d"));
    match v.get("a") {
        Some(json::Valor::Lista(itens)) => {
            assert_eq!(itens.len(), 5);
            assert_eq!(itens[4].texto(), Some("xé \"y\""));
        }
        outro => panic!("unexpected: {outro:?}"),
    }
    assert!(json::parse("{").is_err());
    assert!(json::parse("{} extra").is_err());
    assert_eq!(json::numero(143.10), "143.1");
    assert_eq!(json::numero(6.0), "6");
}

#[test]
fn health_and_atlas_api_payloads() {
    assert_eq!(
        nucleo::health_json(),
        "{\"ok\":true,\"agente\":\"ara1027\",\"porta\":10270}"
    );
    let filtrado = nucleo::atlas_de_texto(r#"{"soil_type":"Gleysol"}"#, "en").unwrap();
    let v = json::parse(&filtrado).unwrap();
    assert_eq!(v.get("total").and_then(|t| t.numero()), Some(2.0));
    assert_eq!(v.get("area_total_ha").and_then(|t| t.numero()), Some(23.3));
    let vazio = nucleo::atlas_de_texto("", "en").unwrap();
    assert_eq!(
        json::parse(&vazio).unwrap().get("total").and_then(|t| t.numero()),
        Some(12.0)
    );
    let proprio = nucleo::atlas_de_texto(
        r#"{"parcels":[{"name":"A","soil_type":"Neosol","texture":"sandy","land_use":"fallow","area_ha":2,"row":0,"col":0}],"filters":{"land_use":"coffee"}}"#,
        "en",
    )
    .unwrap();
    assert_eq!(
        json::parse(&proprio).unwrap().get("total").and_then(|t| t.numero()),
        Some(0.0)
    );
    assert!(nucleo::atlas_de_texto("{broken", "en").is_err());
}

#[test]
fn chart_is_deterministic_svg() {
    let a = grafico::grafico_svg();
    assert_eq!(a, grafico::grafico_svg());
    assert!(a.starts_with("<svg "));
    assert!(a.contains("Soil Atlas"));
    assert!(a.contains("Latosol"));
    assert!(a.contains("53.8 ha"));
    assert!(a.trim_end().ends_with("</svg>"));
}

#[test]
fn localized_notes_cover_three_languages() {
    assert!(nucleo::nota("en").contains("official pedological survey"));
    assert!(nucleo::nota("pt").contains("levantamento pedológico oficial"));
    assert!(nucleo::nota("es").contains("estudio edafológico oficial"));
    assert!(nucleo::demo_json("pt").contains("\"lang\":\"pt\""));
    assert!(nucleo::demo_json("es").contains("\"lang\":\"es\""));
}

/// Extract the i18n keys of one language block (`en:{ ... }`) from the page.
fn chaves_i18n(pagina: &str, lang: &str) -> BTreeSet<String> {
    let inicio = pagina
        .find(&format!("\n{lang}:{{"))
        .unwrap_or_else(|| panic!("missing {lang} dictionary"))
        + lang.len()
        + 3;
    let resto = &pagina[inicio..];
    let fim = resto.find("\n}").expect("dictionary end");
    resto[..fim]
        .lines()
        .filter_map(|linha| {
            let linha = linha.trim();
            let (chave, _) = linha.split_once(':')?;
            let chave = chave.trim();
            if !chave.is_empty()
                && chave
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_')
            {
                Some(chave.to_string())
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn page_is_fully_trilingual_with_equal_keys() {
    let en = chaves_i18n(web::PAGINA, "en");
    let pt = chaves_i18n(web::PAGINA, "pt");
    let es = chaves_i18n(web::PAGINA, "es");
    assert!(en.len() >= 45, "only {} keys", en.len());
    assert_eq!(en, pt, "en/pt key sets differ");
    assert_eq!(en, es, "en/es key sets differ");
    for trecho in [
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
        "localStorage.getItem(\"ara1027-lang\")",
        "localStorage.setItem(\"ara1027-lang\"",
        "document.documentElement.lang",
        "<html lang=\"en\">",
        "flex-wrap:wrap",
        "minmax(",
        "/api/demo",
        "/api/atlas",
        "Soil Atlas",
        "Atlas de Solo",
        "Atlas de Suelo",
    ] {
        assert!(web::PAGINA.contains(trecho), "page missing {trecho}");
    }
    // No external resources: no CDN, no remote scripts/styles.
    assert!(!web::PAGINA.contains("http://"));
    assert!(!web::PAGINA.contains("https://"));
    assert!(!web::PAGINA.contains("cdn"));
}

#[test]
fn three_readmes_exist_and_link_each_other() {
    let en = std::fs::read_to_string(raiz().join("README.md")).unwrap();
    let pt = std::fs::read_to_string(raiz().join("README.pt-BR.md")).unwrap();
    let es = std::fs::read_to_string(raiz().join("README.es.md")).unwrap();
    for readme in [&en, &pt, &es] {
        assert!(readme.contains("README.md"), "missing link to README.md");
        assert!(readme.contains("README.pt-BR.md"));
        assert!(readme.contains("README.es.md"));
        assert!(readme.contains("assets/demo.gif"));
        assert!(readme.contains("assets/print.png"));
        assert!(readme.contains("assets/grafico.svg"));
        assert!(readme.contains("127.0.0.1:10270"));
        assert!(readme.contains("/api/health"));
        assert!(readme.contains("/api/atlas"));
    }
    assert!(en.contains("Soil Atlas"));
    assert!(pt.contains("Atlas de Solo"));
    assert!(es.contains("Atlas de Suelo"));
}
