//! Two conversions from one type of the program into types Blood has as one, and one of them
//! calling the other.

mod builder {
    pub mod os_str {
        #[derive(Clone)]
        pub struct OsStr(pub String);

        impl From<OsStr> for std::ffi::OsString {
            fn from(name: OsStr) -> Self {
                name.0.into()
            }
        }

        impl From<OsStr> for std::path::PathBuf {
            fn from(name: OsStr) -> Self {
                std::ffi::OsString::from(name).into()
            }
        }
    }
}

pub fn run() -> String {
    let name = builder::os_str::OsStr("a/b".to_string());
    let os: std::ffi::OsString = name.clone().into();
    let path = std::path::PathBuf::from(name);
    format!("{} {}", os.len(), path.display())
}
