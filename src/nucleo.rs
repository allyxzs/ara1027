//! Core of the Soil Atlas: parcels, filters and statistics.
//! Pure, testable logic — no I/O, no network, no external crates.
//!
//! Honest limits: the bundled parcels are illustrative local data.
//! This tool does not replace an official pedological survey
//! (levantamento pedológico oficial / estudio edafológico oficial).

use crate::json::{self, Valor};

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 10270;
pub const DATA_DEMO: &str = "2026-12-17";

#[derive(Debug, Clone, PartialEq)]
pub struct Parcela {
    pub nome: String,
    pub tipo: String,    // soil type, e.g. "Latosol"
    pub textura: String, // e.g. "clay"
    pub uso: String,     // land use, e.g. "coffee"
    pub area_ha: f64,
    pub linha: u32,  // grid row, 0-based
    pub coluna: u32, // grid column, 0-based
    pub ph: f64,
    pub umidade: f64, // percent 0..=100
}

impl Parcela {
    pub fn validar(&self) -> Result<(), String> {
        if self.nome.trim().is_empty() {
            return Err("parcel with empty name".to_string());
        }
        for (campo, valor) in [
            ("soil type", &self.tipo),
            ("texture", &self.textura),
            ("land use", &self.uso),
        ] {
            if valor.trim().is_empty() {
                return Err(format!("parcel {:?}: empty {campo}", self.nome));
            }
        }
        if !(self.area_ha > 0.0) || !self.area_ha.is_finite() {
            return Err(format!("parcel {:?}: area_ha must be > 0", self.nome));
        }
        if !(0.0..=14.0).contains(&self.ph) {
            return Err(format!("parcel {:?}: pH must be within 0..14", self.nome));
        }
        if !(0.0..=100.0).contains(&self.umidade) {
            return Err(format!(
                "parcel {:?}: moisture must be within 0..100",
                self.nome
            ));
        }
        Ok(())
    }

    pub fn para_json(&self) -> String {
        format!(
            "{{\"name\":{},\"soil_type\":{},\"texture\":{},\"land_use\":{},\"area_ha\":{},\"row\":{},\"col\":{},\"ph\":{},\"moisture\":{}}}",
            json::texto(&self.nome),
            json::texto(&self.tipo),
            json::texto(&self.textura),
            json::texto(&self.uso),
            json::numero(self.area_ha),
            self.linha,
            self.coluna,
            json::numero(self.ph),
            json::numero(self.umidade),
        )
    }
}

/// Illustrative demo parcels on a 3x4 grid (fixed, deterministic).
pub fn demo_parcelas() -> Vec<Parcela> {
    let p = |nome: &str,
             tipo: &str,
             textura: &str,
             uso: &str,
             area_ha: f64,
             linha: u32,
             coluna: u32,
             ph: f64,
             umidade: f64| Parcela {
        nome: nome.to_string(),
        tipo: tipo.to_string(),
        textura: textura.to_string(),
        uso: uso.to_string(),
        area_ha,
        linha,
        coluna,
        ph,
        umidade,
    };
    vec![
        p("Alto Café", "Latosol", "clay", "coffee", 18.5, 0, 0, 5.6, 62.0),
        p("Terraço Norte", "Argisol", "sandy clay", "pasture", 12.0, 0, 1, 5.9, 48.0),
        p("Mata Ciliar", "Gleysol", "silty", "forest", 9.4, 0, 2, 5.2, 81.0),
        p("Baixada Leste", "Planosol", "loamy", "vegetables", 7.8, 0, 3, 6.1, 70.0),
        p("Chapada Central", "Latosol", "clay", "soy", 24.6, 1, 0, 5.8, 55.0),
        p("Encosta Sul", "Cambisol", "loamy", "pasture", 11.3, 1, 1, 5.4, 44.0),
        p("Areal", "Neosol", "sandy", "fallow", 6.2, 1, 2, 5.0, 28.0),
        p("Horta do Vale", "Argisol", "loamy", "vegetables", 4.9, 1, 3, 6.4, 73.0),
        p("Pomar Velho", "Latosol", "sandy clay", "coffee", 10.7, 2, 0, 5.7, 58.0),
        p("Brejo", "Gleysol", "clay", "forest", 13.9, 2, 1, 5.1, 88.0),
        p("Pedreira Alta", "Neosol", "sandy", "pasture", 8.6, 2, 2, 5.3, 33.0),
        p("Várzea", "Planosol", "silty", "soy", 15.2, 2, 3, 6.0, 76.0),
    ]
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Filtros {
    pub tipo: Option<String>,
    pub uso: Option<String>,
    pub textura: Option<String>,
}

fn normalizar_filtro(v: Option<&str>) -> Option<String> {
    match v.map(|s| s.trim().to_lowercase()) {
        Some(s) if !s.is_empty() && s != "all" && s != "todos" && s != "todas" => Some(s),
        _ => None,
    }
}

impl Filtros {
    pub fn novos(tipo: Option<&str>, uso: Option<&str>, textura: Option<&str>) -> Filtros {
        Filtros {
            tipo: normalizar_filtro(tipo),
            uso: normalizar_filtro(uso),
            textura: normalizar_filtro(textura),
        }
    }
    pub fn aceita(&self, p: &Parcela) -> bool {
        let bate = |filtro: &Option<String>, valor: &str| match filtro {
            None => true,
            Some(f) => valor.to_lowercase() == *f,
        };
        bate(&self.tipo, &p.tipo) && bate(&self.uso, &p.uso) && bate(&self.textura, &p.textura)
    }
    pub fn para_json(&self) -> String {
        let campo = |v: &Option<String>| match v {
            Some(s) => json::texto(s),
            None => "null".to_string(),
        };
        format!(
            "{{\"soil_type\":{},\"land_use\":{},\"texture\":{}}}",
            campo(&self.tipo),
            campo(&self.uso),
            campo(&self.textura)
        )
    }
}

pub fn filtrar(parcelas: &[Parcela], filtros: &Filtros) -> Vec<Parcela> {
    parcelas
        .iter()
        .filter(|p| filtros.aceita(p))
        .cloned()
        .collect()
}

/// Parcel card lookup ("ficha da parcela") by exact name, case-insensitive.
pub fn ficha<'a>(parcelas: &'a [Parcela], nome: &str) -> Option<&'a Parcela> {
    parcelas
        .iter()
        .find(|p| p.nome.to_lowercase() == nome.trim().to_lowercase())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Grupo {
    pub rotulo: String,
    pub area_ha: f64,
    pub parcelas: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Estatisticas {
    pub total: usize,
    pub area_total_ha: f64,
    pub area_por_tipo: Vec<Grupo>,
    pub area_por_uso: Vec<Grupo>,
    pub maior: Option<Parcela>,
    pub diversidade_tipos: usize,
    pub ph_medio: f64,
    pub umidade_media: f64,
}

fn agrupar(parcelas: &[Parcela], chave: fn(&Parcela) -> &str) -> Vec<Grupo> {
    let mut grupos: Vec<Grupo> = Vec::new();
    for p in parcelas {
        let rotulo = chave(p);
        match grupos.iter_mut().find(|g| g.rotulo == rotulo) {
            Some(g) => {
                g.area_ha += p.area_ha;
                g.parcelas += 1;
            }
            None => grupos.push(Grupo {
                rotulo: rotulo.to_string(),
                area_ha: p.area_ha,
                parcelas: 1,
            }),
        }
    }
    grupos.sort_by(|a, b| {
        b.area_ha
            .partial_cmp(&a.area_ha)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.rotulo.cmp(&b.rotulo))
    });
    grupos
}

pub fn estatisticas(parcelas: &[Parcela]) -> Estatisticas {
    let area_total: f64 = parcelas.iter().map(|p| p.area_ha).sum();
    let area_por_tipo = agrupar(parcelas, |p| &p.tipo);
    let area_por_uso = agrupar(parcelas, |p| &p.uso);
    let maior = parcelas
        .iter()
        .max_by(|a, b| {
            a.area_ha
                .partial_cmp(&b.area_ha)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .cloned();
    let (ph_medio, umidade_media) = if area_total > 0.0 {
        (
            parcelas.iter().map(|p| p.ph * p.area_ha).sum::<f64>() / area_total,
            parcelas.iter().map(|p| p.umidade * p.area_ha).sum::<f64>() / area_total,
        )
    } else {
        (0.0, 0.0)
    };
    Estatisticas {
        total: parcelas.len(),
        area_total_ha: area_total,
        diversidade_tipos: area_por_tipo.len(),
        area_por_tipo,
        area_por_uso,
        maior,
        ph_medio,
        umidade_media,
    }
}

fn grupos_json(grupos: &[Grupo]) -> String {
    let itens: Vec<String> = grupos
        .iter()
        .map(|g| {
            format!(
                "{{\"label\":{},\"area_ha\":{},\"parcels\":{}}}",
                json::texto(&g.rotulo),
                json::numero(g.area_ha),
                g.parcelas
            )
        })
        .collect();
    format!("[{}]", itens.join(","))
}

pub fn nota(lang: &str) -> &'static str {
    match lang {
        "pt" => "Dados ilustrativos e locais; não substitui levantamento pedológico oficial.",
        "es" => "Datos ilustrativos y locales; no sustituye un estudio edafológico oficial.",
        _ => "Illustrative local data; it does not replace an official pedological survey.",
    }
}

/// Full atlas JSON for a parcel set after filters.
pub fn atlas_json(parcelas: &[Parcela], filtros: &Filtros, lang: &str) -> String {
    let filtradas = filtrar(parcelas, filtros);
    let e = estatisticas(&filtradas);
    let lista: Vec<String> = filtradas.iter().map(|p| p.para_json()).collect();
    let maior = match &e.maior {
        Some(p) => p.para_json(),
        None => "null".to_string(),
    };
    format!(
        "{{\"agent\":\"ara1027\",\"name\":\"Soil Atlas\",\"date\":\"{DATA_DEMO}\",\"lang\":{},\"illustrative\":true,\"note\":{},\"filters\":{},\"total\":{},\"area_total_ha\":{},\"parcels\":[{}],\"stats\":{{\"area_by_type\":{},\"area_by_use\":{},\"largest\":{},\"diversity_types\":{},\"avg_ph\":{},\"avg_moisture\":{}}}}}",
        json::texto(lang),
        json::texto(nota(lang)),
        filtros.para_json(),
        e.total,
        json::numero(e.area_total_ha),
        lista.join(","),
        grupos_json(&e.area_por_tipo),
        grupos_json(&e.area_por_uso),
        maior,
        e.diversidade_tipos,
        json::numero(e.ph_medio),
        json::numero(e.umidade_media),
    )
}

pub fn demo_json(lang: &str) -> String {
    atlas_json(&demo_parcelas(), &Filtros::default(), lang)
}

pub fn health_json() -> String {
    format!("{{\"ok\":true,\"agente\":\"ara1027\",\"porta\":{PORTA}}}")
}

// ---- input parsing -------------------------------------------------------

fn campo_texto(obj: &Valor, chaves: &[&str]) -> Option<String> {
    chaves
        .iter()
        .find_map(|c| obj.get(c).and_then(|v| v.texto()).map(|s| s.to_string()))
}

fn campo_numero(obj: &Valor, chaves: &[&str]) -> Option<f64> {
    chaves.iter().find_map(|c| obj.get(c).and_then(|v| v.numero()))
}

fn parcela_de_valor(obj: &Valor) -> Result<Parcela, String> {
    let nome = campo_texto(obj, &["name", "nome"]).ok_or("parcel without name/nome")?;
    let inteiro = |chaves: &[&str], campo: &str| -> Result<u32, String> {
        let n = campo_numero(obj, chaves)
            .ok_or_else(|| format!("parcel {nome:?}: missing {campo}"))?;
        if n < 0.0 || n.fract() != 0.0 || n > 10_000.0 {
            return Err(format!("parcel {nome:?}: {campo} must be a grid index >= 0"));
        }
        Ok(n as u32)
    };
    let parcela = Parcela {
        nome: nome.clone(),
        tipo: campo_texto(obj, &["soil_type", "type", "tipo"])
            .ok_or_else(|| format!("parcel {nome:?}: missing soil_type/tipo"))?,
        textura: campo_texto(obj, &["texture", "textura"])
            .ok_or_else(|| format!("parcel {nome:?}: missing texture/textura"))?,
        uso: campo_texto(obj, &["land_use", "use", "uso"])
            .ok_or_else(|| format!("parcel {nome:?}: missing land_use/uso"))?,
        area_ha: campo_numero(obj, &["area_ha", "area"])
            .ok_or_else(|| format!("parcel {nome:?}: missing area_ha"))?,
        linha: inteiro(&["row", "linha"], "row/linha")?,
        coluna: inteiro(&["col", "column", "coluna"], "col/coluna")?,
        ph: campo_numero(obj, &["ph", "pH"]).unwrap_or(6.0),
        umidade: campo_numero(obj, &["moisture", "umidade", "humedad"]).unwrap_or(50.0),
    };
    parcela.validar()?;
    Ok(parcela)
}

fn parcelas_de_lista(lista: &[Valor]) -> Result<Vec<Parcela>, String> {
    if lista.is_empty() {
        return Err("empty parcel list".to_string());
    }
    lista.iter().map(parcela_de_valor).collect()
}

/// Accepts `{"parcels":[...]}`, `{"parcelas":[...]}` or a bare `[...]`.
/// Field names may be English or Portuguese (name/nome, soil_type/tipo, …).
pub fn parse_parcelas(texto_json: &str) -> Result<Vec<Parcela>, String> {
    let raiz = json::parse(texto_json)?;
    match &raiz {
        Valor::Lista(lista) => parcelas_de_lista(lista),
        Valor::Objeto(_) => {
            for chave in ["parcels", "parcelas"] {
                if let Some(Valor::Lista(lista)) = raiz.get(chave) {
                    return parcelas_de_lista(lista);
                }
            }
            Err("expected {\"parcels\":[...]} or a JSON array of parcels".to_string())
        }
        _ => Err("expected a JSON object or array of parcels".to_string()),
    }
}

fn filtros_de_valor(raiz: &Valor) -> Filtros {
    let fonte = raiz
        .get("filters")
        .or_else(|| raiz.get("filtros"))
        .unwrap_or(raiz);
    Filtros::novos(
        campo_texto(fonte, &["soil_type", "type", "tipo"]).as_deref(),
        campo_texto(fonte, &["land_use", "use", "uso"]).as_deref(),
        campo_texto(fonte, &["texture", "textura"]).as_deref(),
    )
}

/// POST /api/atlas body: filters only (applied to the demo atlas), or
/// `{"parcels":[...],"filters":{...}}` with your own local data.
pub fn atlas_de_texto(corpo: &str, lang: &str) -> Result<String, String> {
    if corpo.trim().is_empty() {
        return Ok(demo_json(lang));
    }
    let raiz = json::parse(corpo)?;
    let filtros = filtros_de_valor(&raiz);
    let tem_parcelas = matches!(raiz.get("parcels"), Some(Valor::Lista(_)))
        || matches!(raiz.get("parcelas"), Some(Valor::Lista(_)));
    if tem_parcelas {
        let parcelas = parse_parcelas(corpo)?;
        Ok(atlas_json(&parcelas, &filtros, lang))
    } else {
        Ok(atlas_json(&demo_parcelas(), &filtros, lang))
    }
}
