//! Servidor local (só 127.0.0.1:6270) e o espelho de moldura dourada:
//! a página congelada refletida dentro da moldura, plaquinha de latão
//! com o inventário e botões em forma de página para trocar o reflexo.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{espelho_demo, paginas_demo};
use crate::json::{campo_string, espelho_json, escapar, pagina_json};
use crate::nucleo::analisar;

pub const PORTA_PADRAO: u16 = 6270;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 627 · Espelho de Sites — moldura em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        if let Ok(mut s) = fluxo {
            let _ = atender(&mut s);
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 1_048_576 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (status, JSON, format!("{{\"erro\":\"{}\"}}", escapar(msg)))
}

fn decodificar_query(s: &str) -> String {
    let mut out = String::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(' '),
            b'%' if i + 2 < bytes.len() => {
                let hex = &s[i + 1..i + 3];
                if let Ok(n) = u8::from_str_radix(hex, 16) {
                    out.push(n as char);
                    i += 2;
                } else {
                    out.push('%');
                }
            }
            b => out.push(b as char),
        }
        i += 1;
    }
    out
}

/// Roteamento puro, testável sem socket.
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let (rota, query) = match caminho.split_once('?') {
        Some((r, q)) => (r, q),
        None => (caminho, ""),
    };
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            "200 OK",
            JSON,
            "{\"ok\":true,\"agente\":\"ara627\",\"nome\":\"Espelho de Sites\",\"porta\":6270}"
                .to_string(),
        ),
        ("GET", "/api/demo") => ("200 OK", JSON, espelho_json(&espelho_demo())),
        ("GET", "/api/pagina") => {
            let nome = query
                .split('&')
                .find_map(|par| par.strip_prefix("nome="))
                .map(decodificar_query);
            match nome {
                None => erro("400 Bad Request", "informe ?nome=index.html"),
                Some(nome) => match paginas_demo().iter().find(|(n, _)| *n == nome) {
                    Some((n, html)) => {
                        let p = analisar(n, html);
                        let mut j = pagina_json(&p);
                        j.pop(); // tira o } para acrescentar o reflexo
                        j.push_str(&format!(",\"html\":\"{}\"}}", escapar(html)));
                        ("200 OK", JSON, j)
                    }
                    None => erro("404 Not Found", "página não está no espelho da demo"),
                },
            }
        }
        ("POST", "/api/analisar") => match campo_string(corpo, "html") {
            Some(html) => {
                if html.len() > 1_000_000 {
                    erro("400 Bad Request", "html grande demais (limite 1 MB)")
                } else {
                    let nome = campo_string(corpo, "nome").unwrap_or_else(|| "pagina.html".into());
                    ("200 OK", JSON, pagina_json(&analisar(&nome, &html)))
                }
            }
            None => erro(
                "400 Bad Request",
                "envie JSON com html (texto) e, se quiser, nome",
            ),
        },
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/pagina")
        | (_, "/api/analisar") => {
            erro("405 Method Not Allowed", "método não permitido neste reflexo")
        }
        _ => erro("404 Not Found", "caminho não encontrado no espelho"),
    }
}

fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 627 · Espelho de Sites</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;
background:radial-gradient(ellipse at 50% 30%,#5a4632,#2e2114 75%);color:#f7efda;
min-height:100vh;padding:28px 16px 40px}
h1{text-align:center;margin:0;font-size:30px;letter-spacing:1px;color:#f2d492}
.sub{text-align:center;font-style:italic;color:#d8c49a;margin:6px 0 22px}
.parede{max-width:900px;margin:0 auto}
.moldura{background:linear-gradient(145deg,#8a6414,#d4af37 30%,#8a6414 55%,#e8c766 80%,#8a6414);
padding:22px;border-radius:26px;box-shadow:0 18px 44px rgba(0,0,0,.6),
inset 0 0 0 4px #6b4d0e;position:relative}
.moldura:before{content:"✦";position:absolute;top:-24px;left:50%;transform:translateX(-50%);
font-size:34px;color:#e8c766;text-shadow:0 2px 6px #000}
.vidro{background:linear-gradient(160deg,#fdf8ea 60%,#e9e2cc);border-radius:12px;
min-height:300px;padding:26px 32px;color:#3a2c1c;position:relative;overflow:hidden}
.vidro:after{content:"";position:absolute;inset:0;pointer-events:none;
background:linear-gradient(115deg,transparent 42%,rgba(255,255,255,.45) 50%,transparent 58%)}
.vidro h2{margin:0 0 4px;font-size:24px}
.vidro .arquivo{font-family:'Courier New',monospace;color:#7a5c2e;font-size:13px}
.vidro .corpo{margin-top:14px;line-height:1.55;white-space:pre-wrap}
.vidro ul{margin:12px 0 0;padding-left:20px;line-height:1.7}
.plaquinha{margin:18px auto 0;max-width:640px;background:linear-gradient(#c9a227,#a8841a);
color:#2e2114;text-align:center;border-radius:6px;padding:12px 18px;
box-shadow:0 6px 16px rgba(0,0,0,.45);font-size:15px}
.plaquinha b{letter-spacing:1px}
.paginas{display:flex;gap:12px;justify-content:center;flex-wrap:wrap;margin-top:20px}
.paginas button{font:inherit;background:#fdf8ea;color:#4a3418;border:2px solid #b8860b;
border-radius:4px 12px 12px 4px;padding:9px 16px;cursor:pointer;
box-shadow:2px 3px 8px rgba(0,0,0,.4)}
.paginas button.sel{background:#f2d492;font-weight:bold}
.analise{max-width:900px;margin:26px auto 0;background:rgba(253,248,234,.08);
border:1px dashed #b8860b;border-radius:10px;padding:16px 20px}
.analise textarea{width:100%;min-height:80px;font-family:'Courier New',monospace;
border-radius:6px;border:none;padding:10px}
.analise button{font:inherit;background:#b8860b;color:#2e2114;border:none;
border-radius:6px;padding:9px 18px;font-weight:bold;cursor:pointer;margin-top:10px}
#resultado{white-space:pre-wrap;font-family:'Courier New',monospace;font-size:13px;
margin-top:12px;color:#ffe9ad}
.rodape{text-align:center;font-style:italic;color:#d8c49a;margin-top:22px}
</style></head><body>
<h1>ARA 627 · Espelho de Sites</h1>
<p class="sub">Cópias navegáveis de páginas, congeladas no seu disco — reflexo da demo, sem rede</p>
<div class="parede">
<div class="moldura"><div class="vidro" id="vidro">
<h2 id="titulo">Carregando o reflexo…</h2>
<div class="arquivo" id="arquivo"></div>
<div class="corpo" id="corpo"></div>
<ul id="refs"></ul>
</div></div>
<div class="plaquinha" id="plaquinha">inventário do espelho…</div>
<div class="paginas" id="paginas"></div>
<div class="analise">
<label for="html">Cole o HTML de uma página para analisar o reflexo (nada sai da máquina):</label>
<textarea id="html" placeholder="&lt;html&gt;&lt;head&gt;&lt;title&gt;Minha página&lt;/title&gt;…"></textarea>
<button id="btn-analisar">Analisar no espelho</button>
<div id="resultado"></div>
</div>
<p class="rodape">Links internos são reescritos para os nomes locais; externos ficam como estão.
Cada cópia leva SHA-256 no manifesto — <em>verificar</em> prova que o reflexo não mudou.</p>
</div>
<script>
function esc(s){const d=document.createElement("div");d.textContent=s;return d.innerHTML}
let demo=null;
fetch("/api/demo").then(r=>r.json()).then(d=>{
 demo=d;
 document.getElementById("plaquinha").innerHTML="<b>ESPELHO DA DEMO</b> · "+
  d.total_paginas+" páginas · "+d.bytes+" bytes · "+d.imagens+" imagem · "+
  d.links_internos_ok+" links internos ok · "+d.quebrados.length+
  " quebrado ("+d.quebrados.map(esc).join(", ")+")";
 const caixa=document.getElementById("paginas");
 d.paginas.forEach((p,i)=>{
  const b=document.createElement("button");b.textContent=p.nome;
  b.onclick=()=>mostrar(p,b);caixa.appendChild(b);
  if(i===0)mostrar(p,b);
 });
});
function mostrar(p,botao){
 document.querySelectorAll(".paginas button").forEach(x=>x.classList.remove("sel"));
 botao.classList.add("sel");
 fetch("/api/pagina?nome="+encodeURIComponent(p.nome)).then(r=>r.json()).then(d=>{
  document.getElementById("titulo").textContent=d.titulo;
  document.getElementById("arquivo").textContent=d.nome+" · "+d.bytes+
   " bytes · "+d.palavras+" palavras · sha256 "+d.sha256.slice(0,12)+"…";
  const texto=d.html.replace(/<script[\s\S]*?<\/script>/gi," ")
   .replace(/<style[\s\S]*?<\/style>/gi," ").replace(/<[^>]+>/g," ")
   .replace(/\s+/g," ").trim();
  document.getElementById("corpo").textContent=texto;
  document.getElementById("refs").innerHTML=d.referencias.map(r=>
   "<li>"+esc(r.elemento)+" → "+esc(r.destino)+" <em>("+esc(r.classe)+")</em></li>").join("");
 });
}
document.getElementById("btn-analisar").onclick=()=>{
 fetch("/api/analisar",{method:"POST",headers:{"Content-Type":"application/json"},
  body:JSON.stringify({html:document.getElementById("html").value})})
 .then(r=>r.json()).then(d=>{
  const el=document.getElementById("resultado");
  if(d.erro){el.textContent="⚠ "+d.erro;return}
  el.textContent="\""+d.titulo+"\" · "+d.bytes+" bytes · "+d.palavras+
   " palavras · "+d.imagens+" imagens\n"+d.referencias.map(r=>
   "  "+r.elemento+" → "+r.destino+" ("+r.classe+")").join("\n")+
   "\nsha256 "+d.sha256;
 });
};
</script></body></html>
"#;
