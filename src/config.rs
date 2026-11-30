use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServicePorts {
    pub apache_enabled: bool,
    pub apache_port: u16,
    pub apache_ssl_enabled: bool,
    pub apache_ssl_port: u16,

    pub nginx_enabled: bool,
    pub nginx_port: u16,
    pub nginx_ssl_enabled: bool,
    pub nginx_ssl_port: u16,

    pub mysql_enabled: bool,
    pub mysql_port: u16,

    pub php_server_enabled: bool,
    pub php_server_port: u16,

    pub redis_enabled: bool,
    pub redis_port: u16,

    pub memcached_enabled: bool,
    pub memcached_port: u16,
    #[serde(default = "default_true")]
    pub mailpit_enabled: bool,
    #[serde(default = "default_mailpit_port")]
    pub mailpit_port: u16,
}

fn default_true() -> bool {
    true
}

fn default_mailpit_port() -> u16 {
    1025
}

impl Default for ServicePorts {
    fn default() -> Self {
        Self {
            apache_enabled: true,
            apache_port: 80,
            apache_ssl_enabled: false,
            apache_ssl_port: 443,
            nginx_enabled: false,
            nginx_port: 8080,
            nginx_ssl_enabled: false,
            nginx_ssl_port: 8443,
            mysql_enabled: true,
            mysql_port: 3306,
            php_server_enabled: false,
            php_server_port: 9000,
            redis_enabled: false,
            redis_port: 6379,
            memcached_enabled: false,
            memcached_port: 11211,
            mailpit_enabled: true,
            mailpit_port: 1025,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailConfig {
    pub catcher_enabled: bool,
    pub catcher_viewer_sec: u32,
    pub sender_enabled: bool,
    pub gmail_address: String,
    pub gmail_password: String,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_auth: bool,
    pub reply_to: String,
}

impl Default for MailConfig {
    fn default() -> Self {
        Self {
            catcher_enabled: true,
            catcher_viewer_sec: 5,
            sender_enabled: false,
            gmail_address: String::new(),
            gmail_password: String::new(),
            smtp_host: "smtp.gmail.com".to_string(),
            smtp_port: 587,
            smtp_auth: true,
            reply_to: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhoenixConfig {
    pub root_dir: String,
    pub document_root: String,
    pub data_dir: String,
    pub hostname_template: String,
    pub language: String,
    pub auto_create_vhosts: bool,
    pub run_on_windows_start: bool,
    pub start_services_auto: bool,
    pub run_minimized: bool,
    pub auto_update: bool,
    pub auto_backup: bool,
    pub auto_backup_hours: u32,
    pub allow_lan_access: bool,
    pub ports: ServicePorts,
    pub mail: MailConfig,
}

impl Default for PhoenixConfig {
    fn default() -> Self {
        Self {
            root_dir: r"C:\phoenix".to_string(),
            document_root: r"C:\phoenix\www".to_string(),
            data_dir: r"C:\phoenix\data".to_string(),
            hostname_template: "{name}.test".to_string(),
            language: "English".to_string(),
            auto_create_vhosts: true,
            run_on_windows_start: false,
            start_services_auto: false,
            run_minimized: false,
            auto_update: true,
            auto_backup: false,
            auto_backup_hours: 24,
            allow_lan_access: false,
            ports: ServicePorts::default(),
            mail: MailConfig::default(),
        }
    }
}

impl PhoenixConfig {
    pub fn config_path() -> PathBuf {
        let mut p = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
        p.set_file_name("phoenix.json");
        p
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str(&content) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&path, json).map_err(|e| e.to_string())
    }
}
