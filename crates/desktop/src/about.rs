pub struct Link {
    pub label: &'static str,
    pub url: &'static str,
    pub icon: &'static str,
}

pub struct Section {
    pub title: &'static str,
    pub links: &'static [Link],
}

pub const SECTIONS: [Section; 2] = [
    Section {
        title: "Caffeinate",
        links: &[
            Link {
                label: "Source code",
                url: "https://github.com/cmglezpdev/caffeinate",
                icon: "code",
            },
            Link {
                label: "Website",
                url: "https://caffeinate.cmglezp.dev",
                icon: "globe",
            },
        ],
    },
    Section {
        title: "Author",
        links: &[
            Link {
                label: "GitHub",
                url: "https://github.com/cmglezpdev",
                icon: "github",
            },
            Link {
                label: "LinkedIn",
                url: "https://www.linkedin.com/in/cmglezpdev/",
                icon: "linkedin",
            },
            Link {
                label: "X",
                url: "https://x.com/cmglezpdev",
                icon: "x",
            },
            Link {
                label: "Portfolio",
                url: "https://cmglezp.dev",
                icon: "user",
            },
        ],
    },
];

pub const COPYRIGHT: &str = "© 2026 Carlos Manuel Gonzalez Peña";
