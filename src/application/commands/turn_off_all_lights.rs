use crate::crud::auth_token::AuthToken;
use reqwest::{Client, Url};

enum Command {
    TurnOffAllLights,
}
impl Command {
    /// Get\Room information
    async fn light_information(ip_address: &String, client: &Client) {
        let url = format!("https://{}/clip/v2/resource/light", ip_address.clone());
        let mut url = Url::parse(&url).expect("Was not able to construct Room search URL");
        url.set_port(Option::Some(443_u16))
            .expect("Not able to port to 443");
        println!("Url is {:?}", url);
        let response = client
            .get(url)
            .send()
            .await
            .expect("Client was not able to search lights");
        println!("Response: {response:?}");
    }

    async fn getCommand<T>(command: T, ip_address: &String, client: &Client, auth_token: &AuthToken)
    where
        T: Fn(&String, &Client) -> void,
    {
    }
}
