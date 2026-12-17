//! Web UI: dark pedological map, brown-gold accent, glass dashboard.
//! Hero = clickable parcel grid (map) + parcel card (detail panel).
//! Full EN/PT/ES interface, English by default, choice in localStorage.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1027 — Soil Atlas</title>
<style>
*{box-sizing:border-box}
body{margin:0;min-height:100vh;color:#f3e5c8;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;
background:radial-gradient(900px 480px at 12% -10%,#5a3a14 0,transparent 60%),
radial-gradient(800px 420px at 95% 0,#3a2a10 0,transparent 55%),
linear-gradient(160deg,#171208,#100c06 55%,#0c0905)}
header{max-width:1180px;margin:0 auto;padding:26px 18px 6px;display:flex;flex-wrap:wrap;gap:14px;align-items:flex-start;justify-content:space-between}
h1{margin:0;font-size:clamp(28px,5vw,44px);letter-spacing:.5px}
h1 .gold{color:#e8b34b;text-shadow:0 0 22px #d9a44166}
.sub{color:#c9b18a;margin:6px 0 0;max-width:640px;line-height:1.45}
.langs{display:flex;gap:6px;background:#ffffff10;border:1px solid #d9a44144;border-radius:999px;padding:5px;backdrop-filter:blur(8px)}
.langs button{border:0;background:transparent;color:#c9b18a;font:inherit;font-weight:700;padding:7px 15px;border-radius:999px;cursor:pointer}
.langs button.on{background:linear-gradient(135deg,#e8b34b,#b07a2e);color:#241703;box-shadow:0 0 16px #d9a44155}
main{max-width:1180px;margin:0 auto;padding:14px 18px 40px;display:grid;gap:16px}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
.card{background:#ffffff0d;border:1px solid #d9a44133;border-radius:20px;padding:16px 18px;backdrop-filter:blur(10px);box-shadow:0 14px 34px #00000055}
.stat b{display:block;font-size:clamp(26px,4vw,38px);color:#ffd98a;line-height:1.05}
.stat span{color:#c9b18a;font-size:13px;text-transform:uppercase;letter-spacing:1px}
.layout{display:grid;grid-template-columns:minmax(0,1.65fr) minmax(260px,1fr);gap:16px;align-items:start}
@media(max-width:820px){.layout{grid-template-columns:1fr}}
h2{margin:0 0 4px;font-size:20px}
.hint{color:#c9b18a;font-size:13px;margin:0 0 12px;line-height:1.45}
.filters{display:flex;flex-wrap:wrap;gap:10px;margin-bottom:14px}
.filters label{display:flex;flex-direction:column;gap:4px;font-size:12px;color:#c9b18a;text-transform:uppercase;letter-spacing:1px;flex:1 1 140px}
select{background:#241a0d;color:#f3e5c8;border:1px solid #d9a44155;border-radius:999px;padding:9px 13px;font:inherit}
#reset{align-self:flex-end;background:transparent;color:#e8b34b;border:1px solid #d9a44188;border-radius:999px;padding:9px 16px;font:inherit;font-weight:700;cursor:pointer}
.map{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:9px}
@media(max-width:560px){.map{grid-template-columns:repeat(2,minmax(0,1fr))}.parcel{grid-column:auto!important;grid-row:auto!important}}
.parcel{border:1px solid #ffffff2a;border-radius:16px;padding:12px;min-height:108px;cursor:pointer;text-align:left;color:#fff7e6;font:inherit;
display:flex;flex-direction:column;gap:3px;transition:transform .15s,box-shadow .15s}
.parcel:hover{transform:translateY(-2px)}
.parcel.sel{outline:2px solid #ffd98a;box-shadow:0 0 22px #d9a44188}
.parcel b{font-size:15px;line-height:1.2}
.parcel small{opacity:.88;font-size:12px;line-height:1.35}
.parcel .area{margin-top:auto;font-weight:800;font-size:17px}
.legend{display:flex;flex-wrap:wrap;gap:8px;margin-top:14px}
.chip{display:inline-flex;align-items:center;gap:7px;background:#ffffff0d;border:1px solid #ffffff22;border-radius:999px;padding:5px 12px;font-size:13px}
.dot{width:12px;height:12px;border-radius:4px}
.detail h3{margin:0 0 2px;font-size:26px;color:#ffd98a}
.rows{display:grid;gap:9px;margin-top:14px}
.row{display:flex;justify-content:space-between;gap:12px;flex-wrap:wrap;border-bottom:1px dashed #d9a44133;padding-bottom:8px}
.row span{color:#c9b18a}.row b{text-align:right}
.meter{height:9px;background:#ffffff14;border-radius:99px;overflow:hidden;margin-top:5px}
.meter i{display:block;height:100%;border-radius:99px;background:linear-gradient(90deg,#b07a2e,#ffd98a)}
.bars{display:grid;gap:9px}
.bar{display:grid;grid-template-columns:minmax(90px,150px) 1fr auto;gap:10px;align-items:center;font-size:14px}
.bar .track{height:14px;background:#ffffff10;border-radius:99px;overflow:hidden}
.bar .fill{height:100%;border-radius:99px;background:linear-gradient(90deg,#8a5a33,#e8b34b)}
.cols{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:16px}
.note{color:#c9b18a;font-size:13px;line-height:1.5}
footer{max-width:1180px;margin:0 auto;padding:0 18px 30px;color:#9a855e;font-size:13px}
</style></head><body>
<header>
<div><h1>ARA 1027 · <span class="gold" data-i18n="title">Soil Atlas</span></h1>
<p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language / Idioma">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button>
</nav>
</header>
<main>
<section class="stats">
<div class="card stat"><b id="st-area">–</b><span data-i18n="stat_area"></span></div>
<div class="card stat"><b id="st-parcels">–</b><span data-i18n="stat_parcels"></span></div>
<div class="card stat"><b id="st-diversity">–</b><span data-i18n="stat_diversity"></span></div>
<div class="card stat"><b id="st-largest">–</b><span data-i18n="stat_largest"></span></div>
</section>
<div class="layout">
<section class="card">
<h2 data-i18n="map_title"></h2><p class="hint" data-i18n="map_hint"></p>
<div class="filters">
<label><span data-i18n="filter_type"></span><select id="f-type"></select></label>
<label><span data-i18n="filter_use"></span><select id="f-use"></select></label>
<label><span data-i18n="filter_texture"></span><select id="f-texture"></select></label>
<button id="reset" data-i18n="reset"></button>
</div>
<div class="map" id="map"></div>
<div class="legend" id="legend"></div>
</section>
<aside class="card detail">
<h2 data-i18n="detail_title"></h2><p class="hint" data-i18n="detail_hint"></p>
<div id="detail"></div>
</aside>
</div>
<div class="cols">
<section class="card"><h2 data-i18n="by_type"></h2><div class="bars" id="by-type"></div></section>
<section class="card"><h2 data-i18n="by_use"></h2><div class="bars" id="by-use"></div></section>
</div>
<p class="note" data-i18n="note"></p>
</main>
<footer data-i18n="footer"></footer>
<script>
const I18N = {
en:{
title:"Soil Atlas",
subtitle:"A pedological map of your land parcels — soil type, texture, land use, area, pH and moisture, all local on 127.0.0.1:10270.",
stat_area:"Total area (ha)",
stat_parcels:"Parcels",
stat_diversity:"Soil types",
stat_largest:"Largest parcel (ha)",
map_title:"Pedological map",
map_hint:"Each tile is a parcel placed on the grid. Click a parcel to open its card; filter by soil type, land use or texture.",
filter_type:"Soil type",
filter_use:"Land use",
filter_texture:"Texture",
all:"All",
reset:"Reset",
detail_title:"Parcel card",
detail_hint:"Details of the selected parcel.",
f_type:"Soil type",
f_texture:"Texture",
f_use:"Land use",
f_area:"Area",
f_position:"Grid position",
f_ph:"pH",
f_moisture:"Moisture",
row_word:"row",
col_word:"column",
by_type:"Area by soil type",
by_use:"Area by land use",
legend:"Legend",
note:"Illustrative local data. This atlas does not replace an official pedological survey — confirm soil classes, pH and moisture with field sampling and a qualified professional.",
footer:"ARA 1027 · Soil Atlas · local and private · no cloud, no telemetry · 127.0.0.1:10270",
loading:"Loading parcels…",
error:"Could not load the local atlas.",
parcels_word:"parcels",
ha:"ha",
soil_Latosol:"Latosol",
soil_Argisol:"Argisol",
soil_Neosol:"Neosol",
soil_Gleysol:"Gleysol",
soil_Cambisol:"Cambisol",
soil_Planosol:"Planosol",
tex_clay:"clay",
tex_sandy_clay:"sandy clay",
tex_sandy:"sandy",
tex_silty:"silty",
tex_loamy:"loamy",
use_coffee:"coffee",
use_pasture:"pasture",
use_forest:"forest",
use_soy:"soy",
use_vegetables:"vegetables",
use_fallow:"fallow"
},
pt:{
title:"Atlas de Solo",
subtitle:"Um mapa pedológico das suas parcelas — tipo de solo, textura, uso da terra, área, pH e umidade, tudo local em 127.0.0.1:10270.",
stat_area:"Área total (ha)",
stat_parcels:"Parcelas",
stat_diversity:"Tipos de solo",
stat_largest:"Maior parcela (ha)",
map_title:"Mapa pedológico",
map_hint:"Cada bloco é uma parcela na grade. Clique numa parcela para abrir a ficha; filtre por tipo de solo, uso ou textura.",
filter_type:"Tipo de solo",
filter_use:"Uso da terra",
filter_texture:"Textura",
all:"Todos",
reset:"Limpar",
detail_title:"Ficha da parcela",
detail_hint:"Detalhes da parcela selecionada.",
f_type:"Tipo de solo",
f_texture:"Textura",
f_use:"Uso da terra",
f_area:"Área",
f_position:"Posição na grade",
f_ph:"pH",
f_moisture:"Umidade",
row_word:"linha",
col_word:"coluna",
by_type:"Área por tipo de solo",
by_use:"Área por uso da terra",
legend:"Legenda",
note:"Dados ilustrativos e locais. Este atlas não substitui levantamento pedológico oficial — confirme classes de solo, pH e umidade com amostragem de campo e profissional qualificado.",
footer:"ARA 1027 · Atlas de Solo · local e privado · sem nuvem, sem telemetria · 127.0.0.1:10270",
loading:"Carregando parcelas…",
error:"Não foi possível carregar o atlas local.",
parcels_word:"parcelas",
ha:"ha",
soil_Latosol:"Latossolo",
soil_Argisol:"Argissolo",
soil_Neosol:"Neossolo",
soil_Gleysol:"Gleissolo",
soil_Cambisol:"Cambissolo",
soil_Planosol:"Planossolo",
tex_clay:"argilosa",
tex_sandy_clay:"argilo-arenosa",
tex_sandy:"arenosa",
tex_silty:"siltosa",
tex_loamy:"franca",
use_coffee:"café",
use_pasture:"pastagem",
use_forest:"mata",
use_soy:"soja",
use_vegetables:"hortaliças",
use_fallow:"pousio"
},
es:{
title:"Atlas de Suelo",
subtitle:"Un mapa edafológico de tus parcelas — tipo de suelo, textura, uso de la tierra, área, pH y humedad, todo local en 127.0.0.1:10270.",
stat_area:"Área total (ha)",
stat_parcels:"Parcelas",
stat_diversity:"Tipos de suelo",
stat_largest:"Parcela mayor (ha)",
map_title:"Mapa edafológico",
map_hint:"Cada bloque es una parcela en la cuadrícula. Haz clic en una parcela para abrir su ficha; filtra por tipo de suelo, uso o textura.",
filter_type:"Tipo de suelo",
filter_use:"Uso de la tierra",
filter_texture:"Textura",
all:"Todos",
reset:"Limpiar",
detail_title:"Ficha de la parcela",
detail_hint:"Detalles de la parcela seleccionada.",
f_type:"Tipo de suelo",
f_texture:"Textura",
f_use:"Uso de la tierra",
f_area:"Área",
f_position:"Posición en la cuadrícula",
f_ph:"pH",
f_moisture:"Humedad",
row_word:"fila",
col_word:"columna",
by_type:"Área por tipo de suelo",
by_use:"Área por uso de la tierra",
legend:"Leyenda",
note:"Datos ilustrativos y locales. Este atlas no sustituye un estudio edafológico oficial — confirma clases de suelo, pH y humedad con muestreo de campo y un profesional cualificado.",
footer:"ARA 1027 · Atlas de Suelo · local y privado · sin nube, sin telemetría · 127.0.0.1:10270",
loading:"Cargando parcelas…",
error:"No se pudo cargar el atlas local.",
parcels_word:"parcelas",
ha:"ha",
soil_Latosol:"Latosol",
soil_Argisol:"Argisol",
soil_Neosol:"Neosol",
soil_Gleysol:"Gleysol",
soil_Cambisol:"Cambisol",
soil_Planosol:"Planosol",
tex_clay:"arcillosa",
tex_sandy_clay:"franco-arcillo-arenosa",
tex_sandy:"arenosa",
tex_silty:"limosa",
tex_loamy:"franca",
use_coffee:"café",
use_pasture:"pastura",
use_forest:"bosque",
use_soy:"soja",
use_vegetables:"hortalizas",
use_fallow:"barbecho"
}
};
const CORES={Latosol:"#a8542a",Argisol:"#c98f4e",Neosol:"#d9c08a",Gleysol:"#5d6b4a",Cambisol:"#8a5a33",Planosol:"#7d6a3a"};
let lang=localStorage.getItem("ara1027-lang")||"en";
if(!I18N[lang])lang="en";
let todos=[],dados=null,selecionada=null;
const t=k=>(I18N[lang]&&I18N[lang][k])||I18N.en[k]||k;
const esc=s=>String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));
const rotulo=(prefixo,v)=>t(prefixo+v.replace(/ /g,"_"))||v;
function opcoes(id,valores,prefixo){
 const sel=document.getElementById(id),atual=sel.value||"all";
 sel.innerHTML='<option value="all">'+esc(t("all"))+"</option>"+
  valores.map(v=>'<option value="'+esc(v)+'">'+esc(rotulo(prefixo,v))+"</option>").join("");
 sel.value=[...sel.options].some(o=>o.value===atual)?atual:"all";
}
function barras(id,grupos,prefixo){
 const max=Math.max(1,...grupos.map(g=>g.area_ha));
 document.getElementById(id).innerHTML=grupos.map(g=>
  '<div class="bar"><span>'+esc(rotulo(prefixo,g.label))+'</span><span class="track"><span class="fill" style="display:block;width:'+
  Math.round(g.area_ha/max*100)+'%"></span></span><b>'+g.area_ha.toFixed(1)+" "+t("ha")+"</b></div>").join("");
}
function detalhe(p){
 if(!p){document.getElementById("detail").innerHTML="<p class='hint'>"+esc(t("detail_hint"))+"</p>";return}
 const linha=(k,v)=>'<div class="row"><span>'+esc(t(k))+"</span><b>"+esc(v)+"</b></div>";
 document.getElementById("detail").innerHTML="<h3>"+esc(p.name)+"</h3><div class='rows'>"+
  linha("f_type",rotulo("soil_",p.soil_type))+linha("f_texture",rotulo("tex_",p.texture))+
  linha("f_use",rotulo("use_",p.land_use))+linha("f_area",p.area_ha.toFixed(1)+" "+t("ha"))+
  linha("f_position",t("row_word")+" "+(p.row+1)+" · "+t("col_word")+" "+(p.col+1))+
  "</div><p class='hint' style='margin:14px 0 0'>"+esc(t("f_ph"))+" · "+p.ph.toFixed(1)+"</p>"+
  "<div class='meter'><i style='width:"+Math.round(p.ph/14*100)+"%'></i></div>"+
  "<p class='hint' style='margin:12px 0 0'>"+esc(t("f_moisture"))+" · "+Math.round(p.moisture)+"%</p>"+
  "<div class='meter'><i style='width:"+Math.round(p.moisture)+"%'></i></div>";
}
function render(){
 if(!dados)return;
 document.getElementById("st-area").textContent=dados.area_total_ha.toFixed(1);
 document.getElementById("st-parcels").textContent=dados.total;
 document.getElementById("st-diversity").textContent=dados.stats.diversity_types;
 document.getElementById("st-largest").textContent=dados.stats.largest?dados.stats.largest.area_ha.toFixed(1):"–";
 const unicos=k=>[...new Set(todos.map(p=>p[k]))].sort();
 opcoes("f-type",unicos("soil_type"),"soil_");
 opcoes("f-use",unicos("land_use"),"use_");
 opcoes("f-texture",unicos("texture"),"tex_");
 document.getElementById("map").innerHTML=dados.parcels.map(p=>{
  const cor=CORES[p.soil_type]||"#8a5a33";
  return '<button class="parcel'+(selecionada===p.name?" sel":"")+'" data-name="'+esc(p.name)+
   '" style="grid-column:'+(p.col+1)+";grid-row:"+(p.row+1)+
   ";background:linear-gradient(150deg,"+cor+"dd,"+cor+"88)"><b>"+esc(p.name)+"</b><small>"+
   esc(rotulo("soil_",p.soil_type))+" · "+esc(rotulo("tex_",p.texture))+"</small><small>"+
   esc(rotulo("use_",p.land_use))+'</small><span class="area">'+p.area_ha.toFixed(1)+" "+t("ha")+"</span></button>";
 }).join("");
 document.querySelectorAll(".parcel").forEach(b=>b.onclick=()=>{
  selecionada=b.dataset.name;
  detalhe(dados.parcels.find(p=>p.name===selecionada));
  render();
 });
 document.getElementById("legend").innerHTML='<span class="chip"><b>'+esc(t("legend"))+"</b></span>"+
  unicos("soil_type").map(v=>'<span class="chip"><span class="dot" style="background:'+
   (CORES[v]||"#8a5a33")+'"></span>'+esc(rotulo("soil_",v))+"</span>").join("");
 barras("by-type",dados.stats.area_by_type,"soil_");
 barras("by-use",dados.stats.area_by_use,"use_");
 detalhe(dados.parcels.find(p=>p.name===selecionada)||dados.parcels[0]||null);
}
function aplicarIdioma(){
 document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.title="ARA 1027 — "+t("title");
 document.querySelectorAll("[data-i18n]").forEach(el=>el.textContent=t(el.dataset.i18n));
 document.querySelectorAll(".langs button").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 render();
}
async function filtrar(){
 const corpo={soil_type:document.getElementById("f-type").value,
  land_use:document.getElementById("f-use").value,
  texture:document.getElementById("f-texture").value};
 const r=await fetch("/api/atlas",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(corpo)});
 dados=await r.json();
 if(!dados.parcels.some(p=>p.name===selecionada))selecionada=dados.parcels[0]?dados.parcels[0].name:null;
 render();
}
["f-type","f-use","f-texture"].forEach(id=>document.getElementById(id).onchange=filtrar);
document.getElementById("reset").onclick=()=>{
 ["f-type","f-use","f-texture"].forEach(id=>document.getElementById(id).value="all");filtrar();};
document.querySelectorAll(".langs button").forEach(b=>b.onclick=()=>{
 lang=b.dataset.lang;localStorage.setItem("ara1027-lang",lang);aplicarIdioma();});
aplicarIdioma();
fetch("/api/demo").then(r=>r.json()).then(d=>{
 todos=d.parcels;dados=d;selecionada=d.parcels[0]?d.parcels[0].name:null;render();
}).catch(()=>{document.getElementById("map").innerHTML="<p>"+esc(t("error"))+"</p>"});
</script></body></html>
"##;
