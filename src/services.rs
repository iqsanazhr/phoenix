use crate::config::PhoenixConfig;
use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceState {
    Stopped,
    Running,
}

#[derive(Debug, Clone)]
pub struct ServiceStatus {
    pub name: &'static str,
    pub port: u16,
    pub state: ServiceState,
    pub version: String,
    pub pid: Option<u32>,
}

pub struct ServiceManager {
    pub children: Vec<(&'static str, Child)>,
    pub logs: Vec<String>,
}

impl ServiceManager {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            logs: vec!["[Phoenix] Engine initialized. Ready.".to_string()],
        }
    }

    pub fn log(&mut self, msg: impl Into<String>) {
        let ts = chrono::Local::now().format("%H:%M:%S");
        self.logs.push(format!("[{}] {}", ts, msg.into()));
        if self.logs.len() > 200 {
            self.logs.remove(0);
        }
    }

    pub fn is_port_open(port: u16) -> bool {
        let addr: SocketAddr = format!("127.0.0.1:{}", port).parse().unwrap();
        TcpStream::connect_timeout(&addr, Duration::from_millis(80)).is_ok()
    }

    fn detect_version_from_dir(root_dir: &str, service_dir: &str, fallback: &str) -> String {
        let dir = Path::new(root_dir).join("bin").join(service_dir);
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    if let Some(name) = entry.file_name().to_str() {
                        // Extract version number e.g. "mysql-8.4.3-winx64" -> "8.4.3"
                        // or "httpd-2.4.66-260223-win64-VS17" -> "2.4.66"
                        for part in name.split('-') {
                            if part.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)
                                && part.contains('.')
                            {
                                return part.to_string();
                            }
                        }
                        return name.to_string();
                    }
                }
            }
        }
        fallback.to_string()
    }

    pub fn probe_services(&self, cfg: &PhoenixConfig) -> Vec<ServiceStatus> {
        let mut list = Vec::new();
        if cfg.ports.apache_enabled {
            list.push(ServiceStatus {
                name: "Apache",
                port: cfg.ports.apache_port,
                state: if Self::is_port_open(cfg.ports.apache_port) {
                    ServiceState::Running
                } else {
                    ServiceState::Stopped
                },
                version: Self::detect_version_from_dir(&cfg.root_dir, "apache", "2.4.x"),
                pid: self.find_pid("Apache"),
            });
        }
        if cfg.ports.nginx_enabled {
            list.push(ServiceStatus {
                name: "Nginx",
                port: cfg.ports.nginx_port,
                state: if Self::is_port_open(cfg.ports.nginx_port) {
                    ServiceState::Running
                } else {
                    ServiceState::Stopped
                },
                version: Self::detect_version_from_dir(&cfg.root_dir, "nginx", "1.26.x"),
                pid: self.find_pid("Nginx"),
            });
        }
        if cfg.ports.mysql_enabled {
            list.push(ServiceStatus {
                name: "MySQL",
                port: cfg.ports.mysql_port,
                state: if Self::is_port_open(cfg.ports.mysql_port) {
                    ServiceState::Running
                } else {
                    ServiceState::Stopped
                },
                version: Self::detect_version_from_dir(&cfg.root_dir, "mysql", "8.0.x"),
                pid: self.find_pid("MySQL"),
            });
        }
        if cfg.ports.mailpit_enabled {
            list.push(ServiceStatus {
                name: "Mailpit",
                port: cfg.ports.mailpit_port,
                state: if Self::is_port_open(cfg.ports.mailpit_port) {
                    ServiceState::Running
                } else {
                    ServiceState::Stopped
                },
                version: Self::detect_version_from_dir(&cfg.root_dir, "mailpit", "1.22.3"),
                pid: self.find_pid("Mailpit"),
            });
        }
        if cfg.ports.php_server_enabled {
            list.push(ServiceStatus {
                name: "PHP",
                port: cfg.ports.php_server_port,
                state: if Self::is_port_open(cfg.ports.php_server_port) {
                    ServiceState::Running
                } else {
                    ServiceState::Stopped
                },
                version: "php-8.3.x".to_string(),
                pid: self.find_pid("PHP"),
            });
        }
        if cfg.ports.redis_enabled {
            list.push(ServiceStatus {
                name: "Redis",
                port: cfg.ports.redis_port,
                state: if Self::is_port_open(cfg.ports.redis_port) {
                    ServiceState::Running
                } else {
                    ServiceState::Stopped
                },
                version: "redis-7.x".to_string(),
                pid: self.find_pid("Redis"),
            });
        }
        if cfg.ports.memcached_enabled {
            list.push(ServiceStatus {
                name: "Memcached",
                port: cfg.ports.memcached_port,
                state: if Self::is_port_open(cfg.ports.memcached_port) {
                    ServiceState::Running
                } else {
                    ServiceState::Stopped
                },
                version: "memcached-1.6".to_string(),
                pid: self.find_pid("Memcached"),
            });
        }
        list
    }

    fn find_pid(&self, name: &str) -> Option<u32> {
        self.children
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, c)| c.id())
    }

    fn find_versioned_exe(base_dir: &Path, sub_rel: &str) -> Option<std::path::PathBuf> {
        let direct = base_dir.join(sub_rel);
        if direct.exists() {
            return Some(direct);
        }
        if let Ok(entries) = fs::read_dir(base_dir) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    let candidate = entry.path().join(sub_rel);
                    if candidate.exists() {
                        return Some(candidate);
                    }
                }
            }
        }
        None
    }

    pub fn sync_virtual_hosts(&mut self, cfg: &PhoenixConfig) {
        let doc_root = Path::new(&cfg.document_root);
        let sites_dir = Path::new(&cfg.root_dir).join("etc").join("apache2").join("sites-enabled");
        let _ = std::fs::create_dir_all(&sites_dir);
        let mut hostnames = Vec::new();
        if let Ok(entries) = std::fs::read_dir(doc_root) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    if let Some(name) = entry.file_name().to_str() {
                        if name.starts_with('.') {
                            continue;
                        }
                        let host = cfg.hostname_template.replace("{name}", name);
                        let conf_path = sites_dir.join(format!("auto.{}.conf", host));
                        if !conf_path.exists() {
                            let proj_path = entry.path().to_string_lossy().replace('\\', "/");
                            let conf = format!(
                                "<VirtualHost *:80>\n    DocumentRoot \"{}\"\n    ServerName {}\n    <Directory \"{}\">\n        AllowOverride All\n        Require all granted\n    </Directory>\n</VirtualHost>\n",
                                proj_path, host, proj_path
                            );
                            let _ = std::fs::write(&conf_path, conf);
                        }
                        hostnames.push(host);
                    }
                }
            }
        }
        if !hostnames.is_empty() {
            let hosts_path = Path::new(r"C:\Windows\System32\drivers\etc\hosts");
            if let Ok(existing) = std::fs::read_to_string(hosts_path) {
                let mut added = String::new();
                for h in &hostnames {
                    if !existing.contains(h) {
                        added.push_str(&format!("\n127.0.0.1 {} # phoenix", h));
                    }
                }
                if !added.is_empty() {
                    let _ = std::fs::write(hosts_path, format!("{}{}", existing, added));
                }
            }
        }
    }

    pub fn start_all(&mut self, cfg: &PhoenixConfig) {
        self.log("Starting enabled services...");
        self.sync_virtual_hosts(cfg);
        let root = Path::new(&cfg.root_dir);

        if cfg.ports.apache_enabled {
            if let Some(exe) = Self::find_versioned_exe(&root.join("bin").join("apache"), r"bin\httpd.exe") {
                self.try_spawn("Apache", &exe, &[]);
            } else {
                self.log("Apache: httpd.exe not found in bin\\apache");
            }
        }
        if cfg.ports.nginx_enabled {
            if let Some(exe) = Self::find_versioned_exe(&root.join("bin").join("nginx"), "nginx.exe") {
                self.try_spawn("Nginx", &exe, &[]);
            } else {
                self.log("Nginx: nginx.exe not found in bin\\nginx");
            }
        }
        if cfg.ports.mysql_enabled {
            if let Some(exe) = Self::find_versioned_exe(&root.join("bin").join("mysql"), r"bin\mysqld.exe") {
                self.try_spawn("MySQL", &exe, &[]);
            } else {
                self.log("MySQL: mysqld.exe not found in bin\\mysql");
            }
        }
        if cfg.ports.mailpit_enabled {
            if let Some(exe) = Self::find_versioned_exe(&root.join("bin").join("mailpit"), "mailpit.exe") {
                self.try_spawn("Mailpit", &exe, &[]);
            }
        }
        if cfg.ports.php_server_enabled {
            if let Some(exe) = Self::find_versioned_exe(&root.join("bin").join("php"), "php-cgi.exe") {
                let bind = format!("127.0.0.1:{}", cfg.ports.php_server_port);
                self.try_spawn("PHP", &exe, &["-b", &bind]);
            } else {
                self.log("PHP: php-cgi.exe not found in bin\\php");
            }
        }
        if cfg.ports.redis_enabled {
            if let Some(exe) = Self::find_versioned_exe(&root.join("bin").join("redis"), "redis-server.exe") {
                self.try_spawn("Redis", &exe, &[]);
            } else {
                self.log("Redis: redis-server.exe not found in bin\\redis");
            }
        }
    }

    fn try_spawn(&mut self, name: &'static str, exe: &Path, args: &[&str]) {
        if !exe.exists() {
            self.log(format!(
                "{}: binary not found at {} (place binaries in {}\\bin)",
                name,
                exe.display(),
                name.to_lowercase()
            ));
            return;
        }
        let mut cmd = Command::new(exe);
        cmd.args(args)
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(parent) = exe.parent() {
            cmd.current_dir(parent);
        }
        match cmd.spawn() {
            Ok(child) => {
                self.log(format!("{} started (PID {})", name, child.id()));
                self.children.push((name, child));
            }
            Err(e) => {
                self.log(format!("Failed to start {}: {}", name, e));
            }
        }
    }

    pub fn stop_all(&mut self) {
        self.log("Stopping all managed services...");
        let drained: Vec<_> = self.children.drain(..).collect();
        for (name, mut child) in drained {
            match child.kill() {
                Ok(_) => self.log(format!("{} stopped.", name)),
                Err(e) => self.log(format!("Failed to stop {}: {}", name, e)),
            }
        }
        // Also ensure no lingering service processes remain on Windows
        let _ = Command::new("taskkill")
            .args([
                "/F",
                "/IM", "httpd.exe",
                "/IM", "mysqld.exe",
                "/IM", "mailpit.exe",
                "/IM", "nginx.exe",
                "/IM", "php-cgi.exe",
                "/IM", "redis-server.exe",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    pub fn scan_vhosts(cfg: &PhoenixConfig) -> Vec<(String, String)> {
        let mut vhosts = Vec::new();
        let doc_root = Path::new(&cfg.document_root);
        if let Ok(entries) = fs::read_dir(doc_root) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    let folder = entry.file_name().to_string_lossy().to_string();
                    if !folder.starts_with('.') {
                        let domain = cfg.hostname_template.replace("{name}", &folder);
                        vhosts.push((folder, domain));
                    }
                }
            }
        }
        vhosts
    }

    pub fn quick_create_website(
        &mut self,
        cfg: &PhoenixConfig,
        project_name: &str,
        template: &str,
    ) -> Result<String, String> {
        let clean_name = project_name.trim().replace(' ', "-");
        if clean_name.is_empty() {
            return Err("Project name cannot be empty.".to_string());
        }
        let target_dir = Path::new(&cfg.document_root).join(&clean_name);
        fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;

        let index_content = match template {
            "Blank PHP" => format!(
                "<?php\necho '<h1>Welcome to {} (Powered by Phoenix)</h1>';\nphpinfo();\n",
                clean_name
            ),
            "HTML5 Starter" => format!(
                "<!DOCTYPE html>\n<html><head><title>{}</title></head>\n<body><h1>{} - Powered by Phoenix</h1></body></html>\n",
                clean_name, clean_name
            ),
            _ => format!(
                "<?php\n// {} ({})\necho 'Phoenix Quick App: {}';\n",
                clean_name, template, clean_name
            ),
        };
        fs::write(target_dir.join("index.php"), index_content).map_err(|e| e.to_string())?;
        let url = format!("http://{}", cfg.hostname_template.replace("{name}", &clean_name));
        self.log(format!("Created website '{}' -> {}", clean_name, url));
        Ok(url)
    }
}
