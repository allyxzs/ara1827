//! Local HTTP server (std only) + trilingual page.
use std::io::{Read, Write};
use std::net::TcpListener;
use crate::json::parse_input;
use crate::nucleo::{demo_input, plan, plan_json};

pub const PORT: u16 = 18270;
pub const I18N_JSON: &str = r##"{"en": {"demo": "Load demo", "details": "Breakdown", "error": "Could not calculate — check the values.", "f_arrival_hour": "Arrival hour (0–23)", "f_gear_per_day": "Gear rental per day", "f_mode": "Transfer mode", "f_own_gear": "Bringing my own gear", "f_pass_per_day": "Lift pass per day", "f_people": "People", "f_ski_days": "Ski days", "f_transfer_km": "Transfer distance (km, one way)", "hero_hint": "Drag the days slider — the cabin climbs the cable.", "loading": "Loading demo…", "local": "Local only · 127.0.0.1 · no cloud", "o_mode_shuttle": "Shuttle", "o_mode_taxi": "Taxi", "o_mode_train": "Train", "r_gear": "Gear rental", "r_pass": "Lift passes", "r_transfer": "Round-trip transfer", "results": "Results", "run": "Calculate", "s_gear_kg": "Gear kg / person", "s_pass_discount_pct": "Pass discount %", "s_per_person": "Per person", "s_per_person_day": "Per person / day", "s_ski_hours": "Ski hours", "s_total": "Total", "subtitle": "Resort transfers, lift passes and gear — priced before the first gondola.", "title": "Ski Trip Transport Planner", "v_fair": "Fair for a ski trip", "v_good_value": "Good value per ski day", "v_pricey": "Pricey — check alternatives", "verdict": "Verdict", "w_almost_discount": "One more ski day unlocks the multi-day pass discount.", "w_late_arrival": "Late arrival: the first ski day is basically lost — consider arriving the evening before.", "w_long_transfer": "Long transfer: over 150 km each way eats into the trip; a closer resort or night train may help.", "w_own_gear_train": "Carrying your own gear on the train: book the luggage/ski rack space ahead.", "warnings": "Heads up"}, "es": {"demo": "Cargar demo", "details": "Desglose", "error": "No se pudo calcular — revisa los valores.", "f_arrival_hour": "Hora de llegada (0–23)", "f_gear_per_day": "Alquiler de equipo por día", "f_mode": "Modo de traslado", "f_own_gear": "Llevo mi propio equipo", "f_pass_per_day": "Pase por día", "f_people": "Personas", "f_ski_days": "Días de esquí", "f_transfer_km": "Distancia del traslado (km, solo ida)", "hero_hint": "Arrastra el control de días — la cabina sube por el cable.", "loading": "Cargando demo…", "local": "Solo local · 127.0.0.1 · sin nube", "o_mode_shuttle": "Shuttle", "o_mode_taxi": "Taxi", "o_mode_train": "Tren", "r_gear": "Alquiler de equipo", "r_pass": "Pases de remonte", "r_transfer": "Traslado ida y vuelta", "results": "Resultados", "run": "Calcular", "s_gear_kg": "Kg de equipo / persona", "s_pass_discount_pct": "Descuento del pase %", "s_per_person": "Por persona", "s_per_person_day": "Por persona / día", "s_ski_hours": "Horas de esquí", "s_total": "Total", "subtitle": "Traslados a la estación, pases de remonte y equipo — con precio antes de la primera góndola.", "title": "Planificador de Transporte de Esquí", "v_fair": "Justo para un viaje de esquí", "v_good_value": "Buen precio por día de esquí", "v_pricey": "Caro — mira alternativas", "verdict": "Veredicto", "w_almost_discount": "Un día más de esquí desbloquea el descuento del pase de varios días.", "w_late_arrival": "Llegada tarde: el primer día de esquí está prácticamente perdido — considera llegar la noche anterior.", "w_long_transfer": "Traslado largo: más de 150 km por trayecto consume el viaje; una estación más cercana o un tren nocturno puede ayudar.", "w_own_gear_train": "Llevando equipo propio en el tren: reserva antes el espacio de equipaje/esquís.", "warnings": "Atención"}, "pt": {"demo": "Carregar demo", "details": "Detalhamento", "error": "Não deu para calcular — confira os valores.", "f_arrival_hour": "Hora de chegada (0–23)", "f_gear_per_day": "Aluguel de equipamento por dia", "f_mode": "Modo do transfer", "f_own_gear": "Levo meu próprio equipamento", "f_pass_per_day": "Passe por dia", "f_people": "Pessoas", "f_ski_days": "Dias de esqui", "f_transfer_km": "Distância do transfer (km, só ida)", "hero_hint": "Arraste o controle de dias — a cabine sobe pelo cabo.", "loading": "Carregando demo…", "local": "Só local · 127.0.0.1 · sem nuvem", "o_mode_shuttle": "Shuttle", "o_mode_taxi": "Táxi", "o_mode_train": "Trem", "r_gear": "Aluguel de equipamento", "r_pass": "Passes de teleférico", "r_transfer": "Transfer ida e volta", "results": "Resultados", "run": "Calcular", "s_gear_kg": "Kg de equipamento / pessoa", "s_pass_discount_pct": "Desconto do passe %", "s_per_person": "Por pessoa", "s_per_person_day": "Por pessoa / dia", "s_ski_hours": "Horas de esqui", "s_total": "Total", "subtitle": "Transfer até a estação, passe de teleférico e equipamento — precificados antes da primeira gôndola.", "title": "Planejador de Transporte para Esqui", "v_fair": "Justo para uma viagem de esqui", "v_good_value": "Bom custo por dia de esqui", "v_pricey": "Caro — veja alternativas", "verdict": "Veredito", "w_almost_discount": "Um dia a mais de esqui libera o desconto do passe de vários dias.", "w_late_arrival": "Chegada tarde: o primeiro dia de esqui está praticamente perdido — considere chegar na véspera à noite.", "w_long_transfer": "Transfer longo: mais de 150 km por trecho consome a viagem; uma estação mais perto ou trem noturno pode ajudar.", "w_own_gear_train": "Levando equipamento próprio no trem: reserve antes o espaço de bagagem/esquis.", "warnings": "Atenção"}}"##;
const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1827 — Ski Trip Transport Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:#070b14;color:#eef4ff;min-height:100vh}
body::before{content:'';position:fixed;inset:0;background:radial-gradient(720px 420px at 12% -6%,#e2e8f033,transparent 60%),radial-gradient(640px 420px at 96% 108%,#38bdf822,transparent 60%),linear-gradient(160deg,#0a1020,#070b14 55%,#0b0f1c);z-index:-1}
.wrap{max-width:1180px;margin:0 auto;padding:22px 18px 44px}
.top{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;flex-wrap:wrap}
.logo{width:54px;height:54px;border-radius:16px;background:linear-gradient(140deg,#e2e8f0,#38bdf8);display:grid;place-items:center;font-weight:900;color:#0a0f1a;font-size:15px;box-shadow:0 10px 30px #e2e8f044}
h1{font-size:clamp(24px,4vw,38px);margin:0;letter-spacing:-.02em}
.sub{color:#a9bad6;margin:4px 0 0;max-width:640px}
.pills{display:flex;gap:8px;flex-wrap:wrap}
.pill{border:1px solid #ffffff2e;background:#ffffff14;color:#dbe7ff;border-radius:999px;padding:8px 16px;cursor:pointer;font-weight:700;backdrop-filter:blur(8px)}
.pill.on{background:#e2e8f0;color:#0a0f1a;border-color:transparent}
.grid{display:grid;gap:18px;margin-top:20px}
.layout-a .grid{grid-template-columns:1fr}.layout-a .cols{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:18px}
.layout-b .grid{grid-template-columns:minmax(300px,5fr) minmax(300px,6fr)}
.layout-c .grid{grid-template-columns:minmax(300px,6fr) minmax(280px,5fr)}
.layout-d .grid{grid-template-columns:minmax(320px,6fr) minmax(280px,5fr)}
@media(max-width:820px){.grid{grid-template-columns:1fr!important}}
.card{background:#ffffff10;border:1px solid #ffffff22;border-radius:24px;padding:20px;backdrop-filter:blur(14px);box-shadow:0 18px 44px #00000055;min-width:0}
.card h2{margin:0 0 14px;font-size:17px;letter-spacing:.04em;text-transform:uppercase;color:#e2e8f0}
.fields{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
label{font-size:13px;color:#b9c9e4;display:flex;flex-direction:column;gap:6px}
input,select,textarea{background:#0a1222cc;border:1px solid #ffffff2a;border-radius:12px;color:#fff;padding:10px 12px;font-size:15px;width:100%}
textarea{font-family:ui-monospace,monospace;font-size:12.5px;min-height:150px}
.btns{display:flex;gap:10px;flex-wrap:wrap;margin-top:16px}
.btn{background:linear-gradient(135deg,#e2e8f0,#38bdf8);color:#0a0f1a;border:0;border-radius:999px;padding:12px 24px;font-weight:900;cursor:pointer;font-size:15px}
.btn.ghost{background:#ffffff14;color:#e6efff;border:1px solid #ffffff2e}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(128px,1fr));gap:12px}
.stat{background:#0a1222aa;border:1px solid #ffffff1e;border-radius:18px;padding:14px}
.stat b{display:block;font-size:clamp(22px,3vw,32px);color:#e2e8f0;letter-spacing:-.02em;overflow-wrap:anywhere}
.stat span{font-size:12px;color:#a9bad6;text-transform:uppercase;letter-spacing:.05em}
table{width:100%;border-collapse:collapse;font-size:14px}td,th{padding:8px 6px;border-bottom:1px solid #ffffff18;text-align:left;overflow-wrap:anywhere}
.warn{background:#f59e0b22;border:1px solid #f59e0b66;border-radius:14px;padding:10px 14px;margin-top:10px;font-size:14px}
.verdict{font-size:19px;font-weight:800;color:#38bdf8;margin:6px 0}
.hint{color:#93a7c8;font-size:13px;margin-top:10px}
footer{color:#7e92b5;font-size:13px;margin-top:24px;display:flex;gap:10px;flex-wrap:wrap;justify-content:space-between}
.gondola{width:100%;height:auto;display:block}
#cabin{transform:translate(372px,170px);transition:transform .35s ease}
.stations{display:flex;gap:14px;align-items:center;flex-wrap:wrap;color:#a9bad6;font-size:13px;font-weight:700}
.stations input{flex:1;min-width:140px;accent-color:#38bdf8}</style></head>
<body class="layout-a"><div class="wrap">
<header class="top"><div class="brand"><div class="logo">ARA<br>1827</div>
<div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div></div>
<nav class="pills"><button class="pill" data-lang="en">EN</button><button class="pill" data-lang="pt">PT</button><button class="pill" data-lang="es">ES</button></nav></header>
<div class="grid"><section class="card gondola-card"><h2 data-i18n="hero_hint"></h2>
<svg class="gondola" viewBox="0 0 900 300" role="img" aria-label="gondola cable line">
<polygon points="0,300 300,90 560,300" fill="#16263f"/><polygon points="300,90 258,140 342,140" fill="#e2e8f0"/>
<polygon points="430,300 680,140 900,300" fill="#101c30"/>
<line x1="60" y1="248" x2="840" y2="52" stroke="#e2e8f0" stroke-width="4"/>
<line x1="60" y1="266" x2="840" y2="70" stroke="#ffffff55" stroke-width="2"/>
<g id="cabin"><line x1="0" y1="0" x2="0" y2="34" stroke="#fff" stroke-width="4"/>
<rect x="-46" y="34" width="92" height="74" rx="16" fill="#38bdf8"/>
<rect x="-32" y="48" width="64" height="34" rx="8" fill="#081426"/></g>
<circle cx="60" cy="248" r="12" fill="#e2e8f0"/><circle cx="840" cy="52" r="12" fill="#38bdf8"/>
</svg>
<div class="stations"><span>VALLEY · 1 200 m</span><input type="range" id="heroRange" min="1" max="10" value="4" aria-label="ski days"><span>SUMMIT · 2 850 m</span></div>
</section><div class="cols"><section class="card"><h2 data-i18n="run"></h2><div class="fields"><label><span data-i18n="f_people"></span><input type="number" step="any" data-field="people" id="f_people" value="2"></label>
<label><span data-i18n="f_ski_days"></span><input type="number" step="any" data-field="ski_days" id="f_ski_days" value="4"></label>
<label><span data-i18n="f_transfer_km"></span><input type="number" step="any" data-field="transfer_km" id="f_transfer_km" value="85"></label>
<label><span data-i18n="f_mode"></span><select data-field="mode" id="f_mode"><option value="shuttle" data-i18n="o_mode_shuttle"></option><option value="train" data-i18n="o_mode_train"></option><option value="taxi" data-i18n="o_mode_taxi"></option></select></label>
<label><span data-i18n="f_pass_per_day"></span><input type="number" step="any" data-field="pass_per_day" id="f_pass_per_day" value="62"></label>
<label><span data-i18n="f_gear_per_day"></span><input type="number" step="any" data-field="gear_per_day" id="f_gear_per_day" value="28"></label>
<label><span data-i18n="f_own_gear"></span><input type="checkbox" data-field="own_gear" id="f_own_gear"></label>
<label><span data-i18n="f_arrival_hour"></span><input type="number" step="any" data-field="arrival_hour" id="f_arrival_hour" value="9"></label></div>
<div class="btns"><button class="btn" id="run" data-i18n="run"></button>
<button class="btn ghost" id="demo" data-i18n="demo"></button></div></section><section class="card"><h2 data-i18n="results"></h2>
<div class="verdict" id="verdict"></div><div class="stats" id="stats"></div>
<h2 style="margin-top:20px" data-i18n="details"></h2>
<table><tbody id="rows"></tbody></table><div id="warns"></div></section></div></div>
<footer><span data-i18n="local"></span><span>ara1827 · 127.0.0.1:18270</span></footer>
</div><script>
const I18N = @@I18N@@;
let lang = localStorage.getItem('ara1827-lang') || 'en';
if (!I18N[lang]) lang = 'en';
let last = null;
const $ = s => document.querySelector(s);
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function applyLang(){
  document.documentElement.lang = lang === 'pt' ? 'pt-BR' : lang;
  document.querySelectorAll('[data-i18n]').forEach(el => { el.textContent = t(el.dataset.i18n); });
  document.querySelectorAll('.pill[data-lang]').forEach(b => b.classList.toggle('on', b.dataset.lang === lang));
  if (last) render(last);
}
document.querySelectorAll('.pill[data-lang]').forEach(b => b.addEventListener('click', () => {
  lang = b.dataset.lang; localStorage.setItem('ara1827-lang', lang); applyLang();
}));
function collect(){
  const body = {};
  document.querySelectorAll('[data-field]').forEach(el => {
    const k = el.dataset.field;
    if (el.dataset.type === 'json') { try { Object.assign(body, JSON.parse(el.value)); } catch(e){} }
    else if (el.type === 'checkbox') body[k] = el.checked;
    else if (el.tagName === 'SELECT') body[k] = el.value;
    else body[k] = parseFloat(el.value);
  });
  return body;
}
function fmt(v){
  if (typeof v !== 'number') return String(v);
  return Number.isInteger(v) ? String(v) : v.toFixed(2).replace(/0+$/,'').replace(/\.$/,'');
}
function render(r){
  last = r;
  const st = $('#stats'); st.innerHTML = '';
  Object.keys(r.stats).forEach(k => {
    const d = document.createElement('div'); d.className = 'stat';
    d.innerHTML = '<b></b><span></span>';
    d.querySelector('b').textContent = fmt(r.stats[k]);
    d.querySelector('span').textContent = t('s_' + k);
    st.appendChild(d);
  });
  $('#verdict').textContent = t('v_' + r.verdict);
  const tb = $('#rows'); tb.innerHTML = '';
  (r.rows || []).forEach(row => {
    const tr = document.createElement('tr');
    row.forEach((c, i) => {
      const td = document.createElement('td');
      td.textContent = (i === 0 && I18N.en['r_' + c]) ? t('r_' + c) : fmt(c);
      tr.appendChild(td);
    });
    tb.appendChild(tr);
  });
  const w = $('#warns'); w.innerHTML = '';
  (r.warnings || []).forEach(code => {
    const d = document.createElement('div'); d.className = 'warn'; d.textContent = t('w_' + code); w.appendChild(d);
  });
  if (window.onResult) window.onResult(r);
}
async function post(){
  try {
    const res = await fetch('/api/plan', {method:'POST', headers:{'Content-Type':'application/json'}, body: JSON.stringify(collect())});
    render(await res.json());
  } catch(e){ $('#verdict').textContent = t('error'); }
}
async function demo(){
  try { const res = await fetch('/api/demo'); render(await res.json()); }
  catch(e){ $('#verdict').textContent = t('error'); }
}
$('#run').addEventListener('click', post);
$('#demo').addEventListener('click', demo);
applyLang(); demo();
const cabin=document.getElementById('cabin'), range=document.getElementById('heroRange');
function moveCabin(){const f=(parseFloat(range.value)-1)/9;
 cabin.style.transform='translate('+(60+780*f)+'px,'+(248-196*f)+'px)';
 const fd=document.getElementById('f_ski_days'); if(fd) fd.value=range.value;}
range.addEventListener('input',moveCabin); moveCabin();
</script></body></html>
"##;

pub fn pagina_html() -> String { PAGE.replace("@@I18N@@", I18N_JSON) }

fn respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &str) {
    let msg = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                      status, ctype, body.len(), body);
    let _ = stream.write_all(msg.as_bytes());
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1827 at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 65536];
        let read = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..read]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let line = head.lines().next().unwrap_or("");
        if line.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                    &format!("{{\"ok\":true,\"agente\":\"ara1827\",\"porta\":{}}}", PORT));
        } else if line.starts_with("GET /api/demo") {
            respond(&mut stream, "200 OK", "application/json", &plan_json(&plan(&demo_input())));
        } else if line.starts_with("POST /api/plan") {
            respond(&mut stream, "200 OK", "application/json", &plan_json(&plan(&parse_input(body))));
        } else if line.starts_with("GET / ") || line.starts_with("GET / HTTP") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", &pagina_html());
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
    Ok(())
}
