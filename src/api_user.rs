use gloo_net::http::{Request, RequestBuilder, Response};
use serde::de::DeserializeOwned;
use thiserror::Error;
use crate::models::auth_model::{Token,ApiToken,RegisterUserSchema,LoginUserSchema, UserInfo,JsonResponse,Data,UsersSearchSchema,User,JsonResponseUser,   Error as Errory};

const AUTHORIZATION: &str = "Authorization";

#[derive(Clone, Copy)]
pub struct UnauthorizedApi {
    url: &'static str,
}

#[derive(Clone)]
pub struct AuthorizedApi {
    url: &'static str,
    token: ApiToken,
}

impl UnauthorizedApi {
    pub const fn new(url: &'static str) -> Self {
        Self {url}
    }
    pub async fn register(&self, credentials: &RegisterUserSchema) -> Result<()> {
        let url = format!("{}/auth/register", self.url);
        let _response = Request::post(&url).json(credentials)?.send().await?;
        Ok(())
        //into_json(response).await
    }
    pub async fn login(
        &self,
        credentials: &LoginUserSchema,
    ) -> Result<AuthorizedApi> {
        let url = format!("{}/auth/login", self.url);
        let response = Request::post(&url).json(credentials)?.send().await?;
        let token:Token = into_json(response).await?;

        let api_token = ApiToken{token:token.token};
        Ok(AuthorizedApi::new(self.url, api_token))
    }
}

impl AuthorizedApi {
    pub const fn new(url: &'static str, token: ApiToken) -> Self {
        Self { url, token }
    }
    fn auth_header_value(&self) -> String {
        format!("Bearer {}", self.token.token)
    }
    async fn _send<T>(&self, req: RequestBuilder) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let response = req
            .header(AUTHORIZATION, &self.auth_header_value())
            .send()
            .await?;
        into_json(response).await
    }
    pub async fn logout(&self) -> Result<()> {
        let url = format!("{}/auth/logout", self.url);
        let _response = Request::get(&url)
        .header(AUTHORIZATION, &self.auth_header_value())
        .send()
        .await?;
        Ok(())
    }
    pub async fn user_info(&self) -> Result<UserInfo> {
        let url = format!("{}/users/me", self.url);
        let response = Request::get(&url).header(AUTHORIZATION, &self.auth_header_value())
        .send()
        .await?;
        let rs:Option<JsonResponse> = response.json().await?;
        let usr = match rs{
            Some(_ds) => _ds,
            None => JsonResponse{data:Data{user:UserInfo{id:"".to_string(),name:"".to_string(),email:"".to_string(),profession:"".to_string(),role:"".to_string(),application:"".to_string(),photo:"".to_string(),verified:false,created_at:chrono::Utc::now(),updated_at:chrono::Utc::now()}},status:"".to_string()}
        };
        Ok(usr.data.user)
    }   
    pub fn token(&self) -> &ApiToken {
        &self.token
    }

    pub async fn user_filter(&self, filter: UsersSearchSchema) -> Result<Vec<User>> {
        let url = format!("{}/auth/filters", self.url);
        let response = Request::post(&url)
            .header(AUTHORIZATION, &self.auth_header_value())
            .header("Content-Type", "application/json")
            .json(&filter)?
            .send()
            .await?;
        let rs: Option<JsonResponseUser> = response.json().await?;
        let data = match rs {
            Some(_ds) => _ds.data.users,
            None => Vec::<User>::new(),
        };
        Ok(data)
    }
}

type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Fetch(#[from] gloo_net::Error),
    #[error("{0:?}")]
    Api(Errory),
}

impl From<Errory> for Error {
    fn from(e: Errory) -> Self {
        Self::Api(e)
    }
}

    async fn into_json<T>(response: Response) -> Result<T>
    where
        T: DeserializeOwned,
    {
        // ensure we've got 2xx status
        if response.ok() {
            Ok(response.json().await?)
        } else {
            Err(response.json::<Errory>().await?.into())
        }
    }