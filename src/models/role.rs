use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum StaffRole {
    Recruiter,
    Builder,
    Editor,
    Supplier,
    Guard,
    Sheriff,
    SiegeTeam,
    MallAuthority,
    NewsTeam,
    JrMod,
    SrMod,
    JrAdmin,
    SrAdmin,
    ChfAdmin,
    CoMayor,
}

impl StaffRole {
    pub fn role_name(&self) -> &'static str {
        match self {
            Self::Recruiter => "recruiter",
            Self::Builder => "builder",
            Self::Editor => "editor",
            Self::Supplier => "supplier",
            Self::Guard => "guard",
            Self::Sheriff => "sheriff",
            Self::SiegeTeam => "siege_team",
            Self::MallAuthority => "mall_authority",
            Self::NewsTeam => "news_team",
            Self::JrMod => "jr_mod",
            Self::SrMod => "sr_mod",
            Self::JrAdmin => "jr_admin",
            Self::SrAdmin => "sr_admin",
            Self::ChfAdmin => "chf_admin",
            Self::CoMayor => "co_mayor",
        }
    }

    pub fn from_str(role: &str) -> Option<Self> {
        Some(match role {
            "recruiter" => Self::Recruiter,
            "builder" => Self::Builder,
            "editor" => Self::Editor,
            "supplier" => Self::Supplier,
            "guard" => Self::Guard,
            "sheriff" => Self::Sheriff,
            "siege_team" => Self::SiegeTeam,
            "mall_authority" => Self::MallAuthority,
            "news_team" => Self::NewsTeam,
            "jr_mod" => Self::JrMod,
            "sr_mod" => Self::SrMod,
            "jr_admin" => Self::JrAdmin,
            "sr_admin" => Self::SrAdmin,
            "chf_admin" => Self::ChfAdmin,
            "co_mayor" => Self::CoMayor,
            _ => return None,
        })
    }

    pub fn rank(&self) -> Option<u8> {
        match self {
            Self::JrMod => Some(1),
            Self::SrMod => Some(2),
            Self::JrAdmin => Some(3),
            Self::SrAdmin => Some(4),
            Self::ChfAdmin => Some(5),
            Self::CoMayor => Some(6),
            _ => None,
        }
    }

    pub fn permission_level(&self) -> u8 {
        match self {
            Self::JrMod => 2,
            Self::SrMod | Self::CoMayor => 3,
            Self::JrAdmin => 4,
            Self::SrAdmin => 5,
            Self::ChfAdmin => 6,
            _ => 1,
        }
    }

    pub fn is_authority(&self) -> bool {
        self.rank().is_some()
    }

    pub fn co_mayor_threshold() -> Self {
        Self::SrMod
    }
}
