/// Marks a closed set of selectable variants that can be sampled by type.
pub trait Choice: Copy + 'static {
    const ALL: &'static [Self];
}

/// Adds a stable string representation to a finite choice set.
pub trait CatalogEnum: Choice {
    fn as_str(self) -> &'static str;
}

macro_rules! string_enum {
    (
        pub enum $name:ident {
            $($variant:ident => $value:literal),+ $(,)?
        }
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $($variant),+
        }

        impl Choice for $name {
            const ALL: &'static [Self] = &[
                $(Self::$variant),+
            ];
        }

        impl CatalogEnum for $name {
            fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $value),+
                }
            }
        }
    };
}

string_enum! {
    pub enum CurrencyCode {
        Usd => "USD",
        Eur => "EUR",
        Gbp => "GBP",
        Jpy => "JPY",
        Cny => "CNY",
        Inr => "INR",
        Brl => "BRL",
        Cad => "CAD",
    }
}

string_enum! {
    pub enum RecordStatus {
        Pending => "pending",
        Active => "active",
        Inactive => "inactive",
        Suspended => "suspended",
        Verified => "verified",
        Premium => "premium",
        Trial => "trial",
        Archived => "archived",
    }
}

string_enum! {
    pub enum CountryCode {
        Us => "US",
        Uk => "UK",
        De => "DE",
        Fr => "FR",
        Jp => "JP",
        Cn => "CN",
        In => "IN",
        Br => "BR",
        Ca => "CA",
        Au => "AU",
    }
}

string_enum! {
    pub enum CommonTld {
        Com => "com",
        Net => "net",
        Org => "org",
        Io => "io",
        Dev => "dev",
        App => "app",
    }
}

string_enum! {
    pub enum StreetSuffix {
        Street => "Street",
        Avenue => "Avenue",
        Drive => "Drive",
        Lane => "Lane",
        Road => "Road",
        Boulevard => "Boulevard",
        Way => "Way",
        Court => "Court",
    }
}

string_enum! {
    pub enum CompanySuffix {
        Labs => "Labs",
        Works => "Works",
        Systems => "Systems",
        Industries => "Industries",
        Collective => "Collective",
        Dynamics => "Dynamics",
        Group => "Group",
        Studio => "Studio",
    }
}

string_enum! {
    pub enum RoleLevel {
        Junior => "Junior",
        Senior => "Senior",
        Lead => "Lead",
        Principal => "Principal",
        Staff => "Staff",
    }
}

string_enum! {
    pub enum RoleDomain {
        Data => "Data",
        Platform => "Platform",
        Product => "Product",
        Design => "Design",
        Systems => "Systems",
        Security => "Security",
        Cloud => "Cloud",
        Operations => "Operations",
    }
}

string_enum! {
    pub enum RoleTitle {
        Engineer => "Engineer",
        Analyst => "Analyst",
        Architect => "Architect",
        Manager => "Manager",
        Consultant => "Consultant",
        Coordinator => "Coordinator",
        Specialist => "Specialist",
        Researcher => "Researcher",
    }
}

string_enum! {
    pub enum ProductKind {
        Widget => "Widget",
        Module => "Module",
        Kit => "Kit",
        Engine => "Engine",
        Device => "Device",
        Adapter => "Adapter",
        Sensor => "Sensor",
        Console => "Console",
    }
}

string_enum! {
    pub enum TagLabel {
        Urgent => "urgent",
        Review => "review",
        Blocked => "blocked",
        Export => "export",
        Draft => "draft",
        Priority => "priority",
        Ops => "ops",
        Ready => "ready",
    }
}
