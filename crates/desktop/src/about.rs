pub struct Link {
    pub label: &'static str,
    pub url: &'static str,
    pub icon: &'static str,
}

pub const LINKS: [Link; 6] = [
    Link {
        label: "Source code",
        url: "https://github.com/cmglezpdev/caffeinate",
        icon: "code",
    },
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
        label: "X / Twitter",
        url: "https://twitter.com/cmglezpdev",
        icon: "x",
    },
    Link {
        label: "Website",
        url: "https://cmglezp.dev",
        icon: "globe",
    },
    Link {
        label: "Email",
        url: "mailto:cmglezpdev@gmail.com",
        icon: "mail",
    },
];

pub const COPYRIGHT: &str = "© 2026 Carlos Manuel Gonzalez Peña";
