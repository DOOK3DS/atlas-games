use arena_network::*;
use std::sync::Arc;
use std::time::Duration;

#[tokio::test]
async fn hospedar_e_entrar_pelo_codigo() {
    let servidor = Arc::new(RelayServer::new("127.0.0.1:0").await.unwrap());
    let endereco = servidor.endereco().unwrap().to_string();
    tokio::spawn(Arc::clone(&servidor).iniciar());

    let mut anfitriao = RelayClient::conectar(&endereco).await.unwrap();
    let codigo = anfitriao.criar_sala().await.unwrap();
    assert_eq!((codigo.len(), anfitriao.meu_codigo()), (6, codigo.as_str()));

    let convidado = RelayClient::conectar(&endereco).await.unwrap();
    let onde = convidado.entrar(&codigo.to_lowercase()).await.unwrap();
    assert_eq!(onde.ip().to_string(), "127.0.0.1");
    // O anfitrião fica sabendo de quem chegou.
    let aviso = anfitriao.proximo_evento(Duration::from_secs(2)).await.unwrap();
    assert_eq!(aviso.tipo, RelayMsgType::Conexao);

    assert!(convidado.entrar("ZZZZZZ").await.unwrap_err().to_string().contains("não encontrada"));
    // Fechou o anfitrião: a sala some.
    drop(anfitriao);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(convidado.entrar(&codigo).await.is_err());
}

#[tokio::test]
async fn servidor_que_nao_responde() {
    let cliente = RelayClient::conectar("127.0.0.1:9").await.unwrap();
    assert!(cliente.entrar("ABCDEF").await.is_err());
}
