use chrono::prelude::*;
use serde::{Deserialize,Serialize};

#[derive(Debug, Deserialize,Serialize, Clone)]
pub struct RegisterUserSchema {
    pub name: String,
    pub email: String,
    pub password: String,
    pub profession: String,
}

#[derive(Debug,Clone, Serialize, Deserialize)]
pub struct LoginUserSchema {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize,Serialize)]
pub struct Token{
    pub status: String,
    pub token:  String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ApiToken {
    pub token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Error {
    pub message: String,
}


#[allow(non_snake_case)]
#[derive(Debug,Clone, Serialize, Deserialize)]
pub struct User {
    pub id: uuid::Uuid,
    pub name: String,
    pub email: String,
    pub profession: String,
    pub password: String,
    pub role: String,
    pub application: String,
    pub photo: String,
    pub verified: bool,
    #[serde(rename = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<DateTime<Utc>>,
}


#[derive(Debug,Clone, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: String,
    pub name: String,
    pub email: String,
    pub profession: String,
    pub role: String,
    pub application: String,
    pub photo: String,
    pub verified: bool,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
}


#[derive(Debug,Serialize, Deserialize)]
pub struct Data {
    pub user: UserInfo,
}

#[derive(Debug,Serialize, Deserialize)]
pub struct DataUser {
    pub users: Vec<User>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JsonResponse {
    pub data: Data,
    pub status: String,
}


#[derive(Debug, Serialize, Deserialize)]
pub struct JsonResponseUser {
    pub data: DataUser,
    pub status: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UsersSearchSchema {
    pub application: String,
    pub user_ids: Vec<uuid::Uuid>,
}


#[derive(Debug, Serialize, Deserialize)]
pub struct Activity {
    pub status: String,
    pub  message: String,
}