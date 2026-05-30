use poise::ChoiceParameter;

macro_rules! simple_choice_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $(
                $(#[$variant_meta:meta])*
                $variant:ident => $value:literal
            ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, ChoiceParameter)]
        pub enum $name {
            $(
                $(#[$variant_meta])*
                $variant,
            )+
        }

        impl $name {
            pub const fn as_str(&self) -> &'static str {
                match self {
                    $(Self::$variant => $value,)+
                }
            }
        }
    };
}

simple_choice_enum! {
    /// Allowed progress report project categories.
    pub enum ProjectType {
        #[name = "complex"]
        Complex => "complex",
        #[name = "roads"]
        Roads => "roads",
        #[name = "plots"]
        Plots => "plots",
        #[name = "general"]
        General => "general",
    }
}

simple_choice_enum! {
    /// Allowed invoice purchase categories.
    pub enum PurchaseType {
        #[name = "premium"]
        Premium => "premium",
        #[name = "normal"]
        Normal => "normal",
        #[name = "staff"]
        Staff => "staff",
        #[name = "spawn_house"]
        SpawnHouse => "spawn_house",
    }
}

simple_choice_enum! {
    /// Allowed mall shop billing frequencies.
    pub enum PaymentFrequency {
        #[name = "daily"]
        Daily => "daily",
        #[name = "weekly"]
        Weekly => "weekly",
        #[name = "monthly"]
        Monthly => "monthly",
        #[name = "yearly"]
        Yearly => "yearly",
    }
}

simple_choice_enum! {
    /// Allowed supplier difficulty levels.
    pub enum DifficultyToObtain {
        #[name = "easy"]
        Easy => "easy",
        #[name = "medium"]
        Medium => "medium",
        #[name = "hard"]
        Hard => "hard",
        #[name = "very_hard"]
        VeryHard => "very_hard",
        #[name = "extreme"]
        Extreme => "extreme",
    }
}

simple_choice_enum! {
    /// Allowed demolition removal statuses.
    pub enum RemovalStatus {
        #[name = "yes"]
        Yes => "yes",
        #[name = "no"]
        No => "no",
        #[name = "tbd"]
        Tbd => "tbd",
    }
}

simple_choice_enum! {
    /// Allowed demolition request priorities.
    pub enum Priority {
        #[name = "low"]
        Low => "low",
        #[name = "normal"]
        Normal => "normal",
        #[name = "high"]
        High => "high",
        #[name = "urgent"]
        Urgent => "urgent",
    }
}

simple_choice_enum! {
    /// Allowed eviction reasons.
    pub enum EvictionReason {
        #[name = "inactivity"]
        Inactivity => "inactivity",
        #[name = "rule_violation"]
        RuleViolation => "rule_violation",
        #[name = "other"]
        Other => "other",
    }
}

simple_choice_enum! {
    /// Allowed scroll completion categories.
    pub enum ScrollType {
        #[name = "common"]
        Common => "common",
        #[name = "special"]
        Special => "special",
        #[name = "epic"]
        Epic => "epic",
        #[name = "mythic"]
        Mythic => "mythic",
        #[name = "legendary"]
        Legendary => "legendary",
        #[name = "mystery"]
        Mystery => "mystery",
        #[name = "spawn_egg"]
        SpawnEgg => "spawn_egg",
    }
}


simple_choice_enum! {
    /// Form submission channel targets used by admin configuration.
    pub enum LogChannelTarget {
        #[name = "recruitment"]
        Recruitment => "recruitment",
        #[name = "progress_report"]
        ProgressReport => "progress_report",
        #[name = "purchase_invoice"]
        PurchaseInvoice => "purchase_invoice",
        #[name = "mall_shop"]
        MallShop => "mall_shop",
        #[name = "supplier"]
        Supplier => "supplier",
        #[name = "demolition_report"]
        DemolitionReport => "demolition_report",
        #[name = "demolition_request"]
        DemolitionRequest => "demolition_request",
        #[name = "eviction_report"]
        EvictionReport => "eviction_report",
        #[name = "scroll_completion"]
        ScrollCompletion => "scroll_completion",
    }
}

simple_choice_enum! {
    /// Top-level help categories exposed by the /help command.
    pub enum HelpTopic {
        #[name = "overview"]
        Overview => "overview",
        #[name = "forms"]
        Forms => "forms",
        #[name = "approvals"]
        Approvals => "approvals",
        #[name = "admin"]
        Admin => "admin",
    }
}

simple_choice_enum! {
    /// Actions available for the /role command.
    pub enum RoleAction {
        #[name = "grant"]
        Grant => "grant",
        #[name = "revoke"]
        Revoke => "revoke",
        #[name = "list"]
        List => "list",
    }
}

/// All assignable staff roles as a Discord slash-command choice parameter.
/// `co_mayor` is intentionally excluded — it is derived automatically from
/// authority rank and cannot be granted or revoked manually.
#[derive(Clone, Copy, Debug, PartialEq, Eq, poise::ChoiceParameter)]
pub enum StaffRoleChoice {
    #[name = "recruiter"]
    Recruiter,
    #[name = "builder"]
    Builder,
    #[name = "editor"]
    Editor,
    #[name = "supplier"]
    Supplier,
    #[name = "guard"]
    Guard,
    #[name = "sheriff"]
    Sheriff,
    #[name = "siege_team"]
    SiegeTeam,
    #[name = "mall_authority"]
    MallAuthority,
    #[name = "news_team"]
    NewsTeam,
    #[name = "jr_mod"]
    JrMod,
    #[name = "sr_mod"]
    SrMod,
    #[name = "jr_admin"]
    JrAdmin,
    #[name = "sr_admin"]
    SrAdmin,
    #[name = "chf_admin"]
    ChfAdmin,
}

impl StaffRoleChoice {
    pub fn role_name(&self) -> &'static str {
        match self {
            Self::Recruiter    => "recruiter",
            Self::Builder      => "builder",
            Self::Editor       => "editor",
            Self::Supplier     => "supplier",
            Self::Guard        => "guard",
            Self::Sheriff      => "sheriff",
            Self::SiegeTeam    => "siege_team",
            Self::MallAuthority => "mall_authority",
            Self::NewsTeam     => "news_team",
            Self::JrMod        => "jr_mod",
            Self::SrMod        => "sr_mod",
            Self::JrAdmin      => "jr_admin",
            Self::SrAdmin      => "sr_admin",
            Self::ChfAdmin     => "chf_admin",
        }
    }
}

/// All supported form tables as a Discord slash-command choice parameter.
/// Used by `/export_csv` so admins select from a dropdown instead of typing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, poise::ChoiceParameter)]
pub enum FormTableChoice {
    #[name = "recruitment"]
    Recruitment,
    #[name = "progress_report"]
    ProgressReport,
    #[name = "purchase_invoice"]
    PurchaseInvoice,
    #[name = "mall_shop"]
    MallShop,
    #[name = "supplier"]
    Supplier,
    #[name = "demolition_report"]
    DemolitionReport,
    #[name = "demolition_request"]
    DemolitionRequest,
    #[name = "eviction_report"]
    EvictionReport,
    #[name = "scroll_completion"]
    ScrollCompletion,
}

impl FormTableChoice {
    pub fn table_name(&self) -> &'static str {
        match self {
            Self::Recruitment      => "recruitment",
            Self::ProgressReport   => "progress_report",
            Self::PurchaseInvoice  => "purchase_invoice",
            Self::MallShop         => "mall_shop",
            Self::Supplier         => "supplier",
            Self::DemolitionReport => "demolition_report",
            Self::DemolitionRequest => "demolition_request",
            Self::EvictionReport   => "eviction_report",
            Self::ScrollCompletion => "scroll_completion",
        }
    }
}
