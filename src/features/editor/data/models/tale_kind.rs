use serde::{Deserialize, Serialize};

/// How the parts of a system talk to each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaleKind {
    Http,
    Rest,
    Dns,
    Tcp,
    Tls,
    Balancer,
    Socket,
    Login,
    Jobs,
    Topics,
    Services,
    Containers,
    Copies,
    Transaction,
    Replicas,
    Shards,
    Mvc,
    Components,
    Events,
    Release,
    Middleware,
    Mapper,
}

impl TaleKind {
    pub const WEB: [Self; 7] =
        [Self::Http, Self::Rest, Self::Dns, Self::Tcp, Self::Tls, Self::Socket, Self::Login];
    pub const SERVERS: [Self; 6] =
        [Self::Balancer, Self::Jobs, Self::Topics, Self::Services, Self::Containers, Self::Copies];
    pub const DATA: [Self; 3] = [Self::Transaction, Self::Replicas, Self::Shards];
    pub const FRAMEWORKS: [Self; 6] =
        [Self::Mvc, Self::Components, Self::Events, Self::Release, Self::Middleware, Self::Mapper];

    pub fn all() -> impl Iterator<Item = Self> {
        Self::WEB.into_iter().chain(Self::SERVERS).chain(Self::DATA).chain(Self::FRAMEWORKS)
    }
}
