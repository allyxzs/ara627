//! CLI do ARA 627 · Espelho de Sites: demo, analisar, espelhar, verificar,
//! grafico, serve. Rede só na URL http:// que o usuário indicar.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use ara627::exemplo::{espelho_demo, relatorio_demo};
use ara627::grafico::grafico_svg;
use ara627::nucleo::{analisar, espelhar, ler_manifesto, manifesto_json, sha256_hex};
use ara627::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 627 · Espelho de Sites — cópias navegáveis de páginas, congeladas no seu disco
Links internos reescritos para nomes locais, manifesto com SHA-256 e
verificação do reflexo. Só stdlib do Rust, sem crates externas.

Uso:
  ara627 demo                              reflexo de demonstração (offline)
  ara627 analisar ARQUIVO.html             inventário de uma página local
  ara627 espelhar --pasta SITE --saida ESPELHO
  ara627 espelhar --arquivo pagina.html --saida ESPELHO
  ara627 espelhar --url http://exemplo.org/ --saida ESPELHO
  ara627 verificar ESPELHO                 confere hashes e links do manifesto
  ara627 grafico [caminho]                 SVG (padrão: assets/grafico.svg)
  ara627 serve [porta]                     espelho em http://127.0.0.1:6270/
  ara627 --version | --help

Rede, só quando você manda: --url busca exatamente o endereço indicado
(somente http://; para https, salve a página e use --arquivo/--pasta).
Demo, análise, espelho de pasta e verificação são 100% offline.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resultado = match comando {
        "--help" | "-h" | "help" => {
            println!("{}", AJUDA);
            Ok(())
        }
        "--version" | "-V" | "version" => {
            println!("ara627 {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "demo" => {
            print!("{}", relatorio_demo(&espelho_demo()));
            Ok(())
        }
        "analisar" => analisar_cli(&args[1..]),
        "espelhar" => espelhar_cli(&args[1..]),
        "verificar" => verificar_cli(&args[1..]),
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            std::fs::write(&caminho, grafico_svg())
                .map(|_| println!("gráfico gravado em {}", caminho))
                .map_err(|e| format!("não consegui gravar {}: {}", caminho, e))
        }
        "serve" => {
            let porta = args
                .get(1)
                .and_then(|p| p.parse::<u16>().ok())
                .unwrap_or(PORTA_PADRAO);
            servir(porta).map_err(|e| format!("servidor: {}", e))
        }
        outro => Err(format!("comando desconhecido: {}\n\n{}", outro, AJUDA)),
    };
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {}", e);
            ExitCode::from(2)
        }
    }
}

fn opcoes(args: &[String]) -> BTreeMap<String, String> {
    let mut op = BTreeMap::new();
    let mut i = 0;
    while i + 1 < args.len() {
        if args[i].starts_with("--") {
            op.insert(args[i][2..].to_string(), args[i + 1].clone());
            i += 2;
        } else {
            i += 1;
        }
    }
    op
}

fn analisar_cli(args: &[String]) -> Result<(), String> {
    let caminho = args.first().ok_or("informe o arquivo .html")?;
    let html = std::fs::read_to_string(caminho)
        .map_err(|e| format!("não consegui ler {}: {}", caminho, e))?;
    let nome = Path::new(caminho)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| caminho.clone());
    let p = analisar(&nome, &html);
    println!("{} — \"{}\"", p.nome, p.titulo);
    println!(
        "{} bytes · {} palavras · {} imagens · sha256 {}",
        p.bytes,
        p.palavras,
        p.imagens(),
        p.sha256
    );
    for r in &p.referencias {
        println!("  {} -> {} ({})", r.elemento, r.destino, r.classe);
    }
    Ok(())
}

fn coletar_html(raiz: &Path, atual: &Path, saida: &mut Vec<(String, String)>) -> Result<(), String> {
    let mut entradas: Vec<PathBuf> = std::fs::read_dir(atual)
        .map_err(|e| format!("pasta {}: {}", atual.display(), e))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entradas.sort();
    for caminho in entradas {
        if caminho.is_dir() {
            coletar_html(raiz, &caminho, saida)?;
        } else if caminho
            .extension()
            .map(|e| e == "html" || e == "htm")
            .unwrap_or(false)
        {
            let rel = caminho
                .strip_prefix(raiz)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let html = std::fs::read_to_string(&caminho)
                .map_err(|e| format!("ler {}: {}", caminho.display(), e))?;
            saida.push((rel, html));
        }
    }
    Ok(())
}

fn buscar_url(url: &str) -> Result<String, String> {
    // Só a URL que o usuário indicou, só http:// (sem TLS na stdlib).
    let resto = url.strip_prefix("http://").ok_or(
        "só busco http:// (a stdlib não tem TLS); para https, salve a página e use --arquivo",
    )?;
    let (autoridade, caminho) = match resto.find('/') {
        Some(i) => (&resto[..i], &resto[i..]),
        None => (resto, "/"),
    };
    let mut fluxo = TcpStream::connect(autoridade)
        .map_err(|e| format!("conectar em {}: {}", autoridade, e))?;
    fluxo
        .set_read_timeout(Some(Duration::from_secs(15)))
        .map_err(|e| e.to_string())?;
    let pedido = format!(
        "GET {} HTTP/1.0\r\nHost: {}\r\nUser-Agent: ara627 (espelho local)\r\n\r\n",
        caminho, autoridade
    );
    fluxo.write_all(pedido.as_bytes()).map_err(|e| e.to_string())?;
    let mut resposta = Vec::new();
    fluxo.read_to_end(&mut resposta).map_err(|e| e.to_string())?;
    let texto = String::from_utf8_lossy(&resposta).to_string();
    let (cab, corpo) = texto
        .split_once("\r\n\r\n")
        .ok_or("resposta HTTP sem corpo")?;
    let status = cab.lines().next().unwrap_or("");
    if !status.contains(" 200") {
        return Err(format!("o servidor respondeu: {}", status));
    }
    Ok(corpo.to_string())
}

fn espelhar_cli(args: &[String]) -> Result<(), String> {
    let op = opcoes(args);
    let saida = op.get("saida").cloned().unwrap_or_else(|| "espelho".to_string());
    let (paginas, origem) = if let Some(pasta) = op.get("pasta") {
        let raiz = Path::new(pasta);
        let mut v = Vec::new();
        coletar_html(raiz, raiz, &mut v)?;
        if v.is_empty() {
            return Err(format!("nenhum .html em {}", pasta));
        }
        (v, format!("pasta {}", pasta))
    } else if let Some(arquivo) = op.get("arquivo") {
        let html = std::fs::read_to_string(arquivo)
            .map_err(|e| format!("ler {}: {}", arquivo, e))?;
        let nome = Path::new(arquivo)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "pagina.html".to_string());
        (vec![(nome, html)], format!("arquivo {}", arquivo))
    } else if let Some(url) = op.get("url") {
        let html = buscar_url(url)?;
        (vec![("index.html".to_string(), html)], format!("url {}", url))
    } else {
        return Err("informe --pasta, --arquivo ou --url (e --saida)".to_string());
    };
    let espelho = espelhar(&paginas);
    std::fs::create_dir_all(&saida).map_err(|e| format!("criar {}: {}", saida, e))?;
    for (local, conteudo) in &espelho.arquivos {
        std::fs::write(Path::new(&saida).join(local), conteudo)
            .map_err(|e| format!("gravar {}: {}", local, e))?;
    }
    std::fs::write(
        Path::new(&saida).join("manifesto.json"),
        manifesto_json(&espelho, &origem),
    )
    .map_err(|e| format!("gravar manifesto: {}", e))?;
    println!(
        "espelho em {}/: {} páginas · {} bytes · {} links internos ok · {} quebrado(s)",
        saida,
        espelho.paginas.len(),
        espelho.bytes,
        espelho.internos_ok,
        espelho.quebrados.len()
    );
    for q in &espelho.quebrados {
        println!("  quebrado: {}", q);
    }
    Ok(())
}

fn verificar_cli(args: &[String]) -> Result<(), String> {
    let pasta = args.first().ok_or("informe a pasta do espelho")?;
    let manifesto = std::fs::read_to_string(Path::new(pasta).join("manifesto.json"))
        .map_err(|e| format!("manifesto.json em {}: {}", pasta, e))?;
    let pares = ler_manifesto(&manifesto);
    if pares.is_empty() {
        return Err("manifesto sem arquivos".to_string());
    }
    let mut problemas = 0;
    for (arquivo, esperado) in &pares {
        match std::fs::read(Path::new(pasta).join(arquivo)) {
            Ok(dados) => {
                if sha256_hex(&dados) == *esperado {
                    println!("  ok      {}", arquivo);
                } else {
                    problemas += 1;
                    println!("  MUDOU   {} (hash difere do manifesto)", arquivo);
                }
            }
            Err(_) => {
                problemas += 1;
                println!("  FALTA   {}", arquivo);
            }
        }
    }
    if problemas > 0 {
        return Err(format!("{} problema(s) no reflexo", problemas));
    }
    println!(
        "reflexo íntegro: {} arquivo(s) conferem com o manifesto",
        pares.len()
    );
    Ok(())
}
