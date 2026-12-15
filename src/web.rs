//! UI-objeto do ARA 623: fileira de dominós causa→efeito sobre a mesa.

pub const HTML: &str = r#"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<title>ARA 623 — Regras Se-Então</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;background:radial-gradient(ellipse at 50% 30%,#3a2d55,#201a2e 75%);color:#f2ead8;min-height:100vh}
header{text-align:center;padding:28px 20px 4px}
h1{margin:0;font-size:34px;letter-spacing:1px}
.sub{color:#b9aed6;font-style:italic;margin-top:6px}
.mesa{margin:26px auto 8px;max-width:1060px;background:linear-gradient(180deg,#4a3a6b,#372a52);border:4px solid #171126;border-radius:18px;padding:34px 22px 20px;box-shadow:inset 0 0 60px rgba(0,0,0,.45)}
.fileira{display:flex;align-items:flex-end;gap:14px;justify-content:center;min-height:230px;perspective:700px}
.domino{width:128px;height:208px;background:linear-gradient(160deg,#fffaf0,#e8dcc2);border-radius:14px;border:3px solid #171126;color:#241b3a;padding:12px 10px;transform-origin:bottom center;transition:transform .55s ease-in;box-shadow:0 10px 18px rgba(0,0,0,.4);display:flex;flex-direction:column}
.domino.caido{transform:rotate(72deg) translateY(6px)}
.domino .causa{font-size:12px;line-height:1.35;flex:1}
.domino .meio{border-top:3px solid #241b3a;margin:8px -4px;position:relative}
.domino .meio:after{content:"";position:absolute;left:50%;top:-7px;width:11px;height:11px;margin-left:-6px;border-radius:50%;background:#241b3a}
.domino .efeito{font-family:monospace;font-size:11px;font-weight:bold;color:#7a2d6b}
.domino .n{font-family:monospace;font-size:11px;color:#8a7a5c}
.seta{align-self:center;font-size:26px;color:#e8b64c}
.controles{text-align:center;margin:18px}
button{background:#e8b64c;border:3px solid #171126;border-radius:999px;padding:11px 26px;font-family:Georgia,serif;font-size:16px;font-weight:bold;cursor:pointer;color:#241b3a}
button:active{transform:translateY(2px)}
.abaixo{display:flex;gap:22px;flex-wrap:wrap;justify-content:center;margin:10px auto 40px;max-width:1060px;padding:0 12px}
.folha{background:#f7f0dd;color:#2c2145;border-radius:6px;padding:18px 22px;flex:1;min-width:320px;box-shadow:0 8px 0 rgba(0,0,0,.35)}
.folha h2{margin:0 0 10px;font-size:17px;border-bottom:2px dashed #b3a37e;padding-bottom:6px}
.folha li{font-family:monospace;font-size:12.5px;margin:5px 0}
textarea{width:100%;height:86px;font-family:monospace;font-size:13px;border:2px solid #b3a37e;border-radius:4px;background:#fffdf4;padding:8px}
.campos{display:flex;gap:10px;flex-wrap:wrap;margin:10px 0}.campos label{font-size:13px}
.campos input{width:74px;padding:5px;border:2px solid #b3a37e;border-radius:4px}
#saida{white-space:pre-wrap;font-family:monospace;font-size:12px;background:#171126;color:#b7e4a8;border-radius:6px;padding:12px;min-height:64px}
</style></head><body>
<header><h1>🁢 Regras Se-Então</h1>
<div class="sub">ARA 623 · cada regra é um dominó: a causa em cima, o efeito embaixo — simulação local, nada é acionado de verdade</div></header>
<section class="mesa"><div class="fileira" id="fileira"></div>
<div class="controles"><button id="empurrar">Empurrar o primeiro dominó (rodar a demo)</button>
<button id="levantar">Levantar as peças</button></div></section>
<div class="abaixo">
 <div class="folha"><h2>Registro da queda (demo)</h2><ul id="registro"></ul></div>
 <div class="folha"><h2>Escreva sua regra</h2>
  <textarea id="regras">SE temperatura > 28 E umidade < 40 ENTÃO ligar_ventilador; avisar("ar seco")
SE chuva == true ENTÃO fechar_janela</textarea>
  <div class="campos">
   <label>temperatura <input id="f_temperatura" type="number" value="30"></label>
   <label>umidade <input id="f_umidade" type="number" value="35"></label>
   <label>chuva <select id="f_chuva"><option value="false">false</option><option value="true">true</option></select></label>
  </div>
  <button id="avaliar">Avaliar agora</button>
  <p><div id="saida">As ações são só registradas aqui — nenhum serviço externo é chamado.</div></p></div>
</div>
<script>
let dados=null;
async function carrega(){
 const r=await fetch('/api/demo');dados=await r.json();
 const f=document.getElementById('fileira');f.innerHTML='';
 dados.regras.forEach((regra,i)=>{
  if(i>0){const s=document.createElement('div');s.className='seta';s.textContent='→';f.appendChild(s);}
  const d=document.createElement('div');d.className='domino';d.id='domino-'+regra.numero;
  d.innerHTML=`<span class="n">regra ${regra.numero} · ${regra.disparos} disparo(s)</span><div class="causa">SE ${regra.condicao}</div><div class="meio"></div><div class="efeito">${regra.acoes.join('<br>')}</div>`;
  f.appendChild(d);
 });
 const ul=document.getElementById('registro');ul.innerHTML='';
 dados.registros.forEach(x=>{const li=document.createElement('li');
  li.textContent=`t=${x.t}min regra ${x.regra} caiu → ${x.acoes.join('; ')}`;ul.appendChild(li);});
}
document.getElementById('empurrar').onclick=()=>{
 document.querySelectorAll('.domino').forEach(d=>d.classList.remove('caido'));
 const ordem=[...new Set(dados.registros.map(x=>x.regra))];
 ordem.forEach((n,i)=>setTimeout(()=>document.getElementById('domino-'+n).classList.add('caido'),350*(i+1)));
};
document.getElementById('levantar').onclick=()=>document.querySelectorAll('.domino').forEach(d=>d.classList.remove('caido'));
document.getElementById('avaliar').onclick=async()=>{
 const corpo={regras:document.getElementById('regras').value,
  fatos:{temperatura:+document.getElementById('f_temperatura').value,
         umidade:+document.getElementById('f_umidade').value,
         chuva:document.getElementById('f_chuva').value==='true'}};
 const r=await fetch('/api/avaliar',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(corpo)});
 document.getElementById('saida').textContent=JSON.stringify(await r.json(),null,1);
};
carrega();
</script></body></html>
"#;
