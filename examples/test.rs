use std::error::Error;
use steam_vent::{Connection, ConnectionTrait, ServerList};
use steam_vent_proto::steammessages_gameservers_steamclient::CGameServers_GetServerSteamIDsByIP_Request;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt::init();

    let server_list = ServerList::discover().await?;
    let connection = Connection::anonymous(&server_list).await?;

    println!("requesting servers");

    let mut req = CGameServers_GetServerSteamIDsByIP_Request::new();
    req.server_ips.push("127.0.0.1:27015".into());
    let found = connection.service_method(req).await?;
    for server in found.servers {
        println!("{} is {}", server.addr(), server.steamid());
    }

    Ok(())
}
