//! Trilingual page for ARA 1399 (EN default, PT, ES) — gold-on-black gallery catalog.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1399 — Supreme Culture Hub</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;background:radial-gradient(900px 480px at 50% -14%,#d4af3733,transparent),radial-gradient(700px 500px at 100% 110%,#8a6d1f26,transparent),#0a0906;color:#f3ead2}
.wrap{max-width:1240px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(212,175,55,.07);border:1px solid #d4af3755;border-radius:999px;padding:6px;backdrop-filter:blur(12px);font-family:system-ui,sans-serif}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e8dcc0;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#8a6d1f,#d4af37,#f6d365);color:#171204}
.frame{border:2px solid #d4af37;outline:1px solid #d4af3755;outline-offset:6px;border-radius:6px;padding:26px 28px;margin:26px 0 6px;background:linear-gradient(180deg,rgba(212,175,55,.08),rgba(212,175,55,.02));text-align:center}
h1{font-size:clamp(32px,5.4vw,58px);margin:4px 0 6px;font-variant:small-caps;letter-spacing:.04em;background:linear-gradient(90deg,#f9e08a,#d4af37,#f6d365,#b8860b);-webkit-background-clip:text;background-clip:text;color:transparent}
.sub{color:#d9cba3;max-width:820px;line-height:1.6;margin:0 auto}
.stats{display:flex;flex-wrap:wrap;gap:14px;margin:22px 0;font-family:system-ui,sans-serif}
.stat{flex:1 1 150px;background:rgba(212,175,55,.06);border:1px solid #d4af3744;border-radius:18px;padding:16px 22px;backdrop-filter:blur(14px);text-align:center}
.stat b{font-size:46px;display:block;line-height:1;color:#f6d365;font-family:Georgia,serif}.stat span{color:#cbbd93;font-size:14px}
.card{background:rgba(255,248,225,.04);border:1px solid #d4af373d;border-radius:20px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
input[type=search]{width:100%;padding:15px 18px;border-radius:999px;border:1px solid #d4af3766;background:#14110a;color:#fff8e1;font-size:17px;font-family:system-ui,sans-serif}
.filters{display:flex;flex-wrap:wrap;gap:8px;margin-top:14px;font-family:system-ui,sans-serif}
.filters button{border:1px solid #d4af3766;background:rgba(212,175,55,.05);color:#f3ead2;border-radius:999px;padding:8px 14px;cursor:pointer;font-weight:650}
.filters button.on{background:linear-gradient(90deg,#8a6d1f,#d4af37,#f6d365);color:#171204;font-weight:850}
.flabel{font-family:system-ui,sans-serif;font-size:12px;letter-spacing:.14em;text-transform:uppercase;color:#d4af37;font-weight:800;margin-top:18px}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(252px,1fr));gap:16px;margin-top:18px}
.agent{border:2px solid #d4af37;border-radius:6px;padding:10px;background:#100d07;box-shadow:inset 0 0 0 1px #0a0906,inset 0 0 0 4px #d4af3733,0 10px 28px rgba(0,0,0,.55)}
.plaque{background:linear-gradient(180deg,#1a160c,#12100a);border:1px solid #d4af372e;border-radius:4px;padding:16px;height:100%}
.agent .num{font-size:36px;font-weight:900;color:#f6d365;line-height:1}
.agent h3{margin:8px 0 4px;font-size:19px;font-variant:small-caps;letter-spacing:.02em}
.agent p{color:#d9cba3;line-height:1.5;margin:4px 0 12px;font-size:15px}
.agent .room{font-family:system-ui,sans-serif;font-size:11px;letter-spacing:.12em;text-transform:uppercase;color:#d4af37;font-weight:800}
.agent a{color:#f6d365;font-weight:800;text-decoration:none;border-bottom:2px solid #d4af37;font-family:system-ui,sans-serif;font-size:14px}
textarea{width:100%;min-height:92px;border-radius:14px;border:1px solid #d4af3755;background:#14110a;color:#fff8e1;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 26px;font-weight:850;background:linear-gradient(90deg,#8a6d1f,#d4af37,#f6d365);color:#171204;cursor:pointer;margin-top:12px;font-family:system-ui,sans-serif}
.note{color:#cbbd93;font-size:14px;line-height:1.6;margin-top:14px;font-family:system-ui,sans-serif}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1399 · 13xx</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="frame"><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<div class="stats"><div class="stat"><b id="st-total">100</b><span data-i18n="agents"></span></div>
<div class="stat"><b id="st-themes">–</b><span data-i18n="themes"></span></div>
<div class="stat"><b id="st-roles">–</b><span data-i18n="roles"></span></div>
<div class="stat"><b id="st-showing">100</b><span id="st-showing-lab"></span></div></div>
<section class="card"><label for="q"><strong data-i18n="search"></strong></label>
<input type="search" id="q" style="margin-top:10px">
<div class="flabel" data-i18n="themes"></div><div class="filters" id="themes"></div>
<div class="flabel" data-i18n="roles"></div><div class="filters" id="roles"></div>
<p class="note" data-i18n="catalog_note"></p><div class="grid" id="grid"></div></section>
<section class="card"><h2 data-i18n="try_title"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"title": "Supreme Culture Hub", "subtitle": "The gallery catalog of the ARA 13xx family — culture, memory & future. Browse 100 agents by theme and role, or search by name or number; links only, no network calls from this page's server.", "search": "Search the gallery", "placeholder": "Try: museus, poesia, folclore, 1399…", "all": "All themes", "all_roles": "All roles", "agents": "agents", "themes": "themes", "roles": "roles", "showing": "Showing", "of": "of", "open": "Open on GitHub", "catalog_note": "Agent names and descriptions are shown exactly as defined for the family (Portuguese); role labels are translated for display only.", "try_title": "Search via JSON", "tryhint": "POST a JSON like {\"query\":\"museus\",\"theme\":\"\",\"role\":\"\"} to the local API, or use the filters above.", "run": "Search", "ok": "Search updated.", "err": "Invalid JSON.", "limits": "Honest limits: this hub is an embedded, offline catalog snapshot of ara1300–ara1399. It does not check whether a repository is online or up to date; the GitHub links open only when you click them."}, "pt": {"title": "Central Suprema Cultura", "subtitle": "O catálogo-galeria da família ARA 13xx — cultura, memória & futuro. Navegue pelos 100 agentes por tema e papel, ou busque por nome ou número; só links, sem chamadas de rede do servidor desta página.", "search": "Buscar na galeria", "placeholder": "Tente: museus, poesia, folclore, 1399…", "all": "Todos os temas", "all_roles": "Todos os papéis", "agents": "agentes", "themes": "temas", "roles": "papéis", "showing": "Mostrando", "of": "de", "open": "Abrir no GitHub", "catalog_note": "Nomes e descrições dos agentes aparecem exatamente como definidos para a família (português); os rótulos de papel são traduzidos só para exibição.", "try_title": "Buscar via JSON", "tryhint": "Envie um JSON como {\"query\":\"museus\",\"theme\":\"\",\"role\":\"\"} para a API local, ou use os filtros acima.", "run": "Buscar", "ok": "Busca atualizada.", "err": "JSON inválido.", "limits": "Limites honestos: este hub é um catálogo embutido e offline de ara1300–ara1399. Ele não confere se um repositório está online ou atualizado; os links do GitHub só abrem quando você clica."}, "es": {"title": "Central Suprema Cultura", "subtitle": "El catálogo-galería de la familia ARA 13xx — cultura, memoria y futuro. Recorre los 100 agentes por tema y rol, o busca por nombre o número; solo enlaces, sin llamadas de red del servidor de esta página.", "search": "Buscar en la galería", "placeholder": "Prueba: museus, poesia, folclore, 1399…", "all": "Todos los temas", "all_roles": "Todos los roles", "agents": "agentes", "themes": "temas", "roles": "roles", "showing": "Mostrando", "of": "de", "open": "Abrir en GitHub", "catalog_note": "Los nombres y descripciones de los agentes se muestran tal como se definieron para la familia (portugués); las etiquetas de rol se traducen solo para mostrarlas.", "try_title": "Buscar vía JSON", "tryhint": "Envía un JSON como {\"query\":\"museus\",\"theme\":\"\",\"role\":\"\"} a la API local, o usa los filtros de arriba.", "run": "Buscar", "ok": "Búsqueda actualizada.", "err": "JSON no válido.", "limits": "Límites honestos: este centro es un catálogo integrado y sin conexión de ara1300–ara1399. No comprueba si un repositorio está en línea o actualizado; los enlaces de GitHub solo se abren cuando haces clic."}};
const ROLE_I18N={"en":{"Curador":"Curator","Guia":"Guide","Arquivo":"Archive","Explorador":"Explorer","Ateliê":"Atelier","Central Suprema":"Supreme Hub"},"pt":{"Curador":"Curador","Guia":"Guia","Arquivo":"Arquivo","Explorador":"Explorador","Ateliê":"Ateliê","Central Suprema":"Central Suprema"},"es":{"Curador":"Curador","Guia":"Guía","Arquivo":"Archivo","Explorador":"Explorador","Ateliê":"Taller","Central Suprema":"Central Suprema"}};
let lang=localStorage.getItem("ara1399-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,theme="",role="";
function esc(s){return s.replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function roleName(r){return (ROLE_I18N[lang]&&ROLE_I18N[lang][r])||r;}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 document.getElementById("q").placeholder=I18N[lang].placeholder; if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("st-total").textContent=data.total;
 document.getElementById("st-themes").textContent=data.themes.length;
 document.getElementById("st-roles").textContent=data.roles.length;
 document.getElementById("st-showing").textContent=data.count;
 document.getElementById("st-showing-lab").textContent=t.showing+" "+data.count+" "+t.of+" "+data.total;
 const th=document.getElementById("themes");
 th.innerHTML='<button data-theme="" class="'+(theme===""?"on":"")+'">'+t.all+" · "+data.total+"</button>"+
  data.themes.map(x=>'<button data-theme="'+esc(x.theme)+'" class="'+(theme===x.theme?"on":"")+'">'+esc(x.theme)+" · "+x.count+"</button>").join("");
 th.querySelectorAll("[data-theme]").forEach(b=>b.onclick=()=>{theme=b.dataset.theme;load();});
 const ro=document.getElementById("roles");
 ro.innerHTML='<button data-role="" class="'+(role===""?"on":"")+'">'+t.all_roles+" · "+data.total+"</button>"+
  data.roles.map(x=>'<button data-role="'+esc(x.role)+'" class="'+(role===x.role?"on":"")+'">'+esc(roleName(x.role))+" · "+x.count+"</button>").join("");
 ro.querySelectorAll("[data-role]").forEach(b=>b.onclick=()=>{role=b.dataset.role;load();});
 document.getElementById("grid").innerHTML=data.agents.map(a=>'<article class="agent"><div class="plaque"><div class="num">'+a.n+'</div><div class="room">'+esc(a.theme)+" · "+esc(roleName(a.role))+'</div><h3>'+esc(a.name)+'</h3><p>'+esc(a.desc)+'</p><a href="'+a.url+'" target="_blank" rel="noopener">'+t.open+" ↗</a></div></article>").join("");}
async function load(){const q=document.getElementById("q").value;
 const r=await fetch("/api/catalog?q="+encodeURIComponent(q)+"&theme="+encodeURIComponent(theme)+"&role="+encodeURIComponent(role));
 data=await r.json(); render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1399-lang",lang);apply();});
document.getElementById("q").addEventListener("input",load);
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/search",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); theme=data.theme||""; role=data.role||""; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("input").value=JSON.stringify({query:"museus",theme:"",role:""},null,2);
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();}); apply();
</script></body></html>
"##;
