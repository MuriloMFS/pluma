//! Partes do browser por trás do menu e das Configurações: preferências, senhas, downloads,
//! histórico, dados de sites, zoom e janelas. Módulo filho de `browser` (usa os campos dele).

use std::path::Path;
use std::time::Duration;

use webview2_com::take_pwstr;
use windows::core::{w, Interface, PCWSTR, PWSTR};

use super::*;
use crate::downloads::{self, State};
use crate::events::{PagePrefs, HTTP_OK, PAGE_PREFS};
use crate::passwords::{self, Offer};
use crate::{auth, WindowMode};

/// Preferências das Configurações. Novo campo = entra aqui, com o padrão em `Default`.
#[derive(Clone, PartialEq, serde::Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Prefs {
    /// "auto", "light" ou "dark".
    pub theme: String,
    /// Ao abrir: "newtab", "restore" (abas de antes) ou "home".
    /// (Até a 0.4.0 chamava-se `startup` e vinha em "restore"; o nome novo aplica o padrão novo.)
    pub on_start: String,
    pub home_url: String,
    pub ntp_sites: bool,
    pub ntp_rows: u8,
    pub ntp_count: bool,
    pub passwords_save: bool,
    pub passwords_fill: bool,
    pub passwords_suggest: bool,
    /// Pedir PIN/rosto/digital do Windows para ver ou copiar senhas.
    pub passwords_lock: bool,
    pub forms_fill: bool,
    /// Vazio = pasta Downloads do Windows.
    pub download_dir: String,
    pub download_ask: bool,
    pub switch_to_new: bool,
    pub tab_previews: bool,
    pub https_only: bool,
    pub gpc: bool,
    pub clear_on_exit: bool,
    pub tracking: String,
    pub smartscreen: bool,
    /// Permissões negadas sem perguntar: "notifications", "geolocation", "camera", "microphone".
    pub deny: std::collections::BTreeSet<String>,
    pub zoom: f64,
    pub underline_links: bool,
    pub reduce_motion: bool,
    pub show_split: bool,
    pub show_memory: bool,
    pub suggest_bookmarks: bool,
    pub suggest_history: bool,
    pub suggest_tabs: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            theme: "auto".into(),
            on_start: "newtab".into(),
            home_url: String::new(),
            ntp_sites: true,
            ntp_rows: 2,
            ntp_count: true,
            passwords_save: true,
            passwords_fill: true,
            passwords_suggest: true,
            passwords_lock: true,
            forms_fill: true,
            download_dir: String::new(),
            download_ask: false,
            switch_to_new: false,
            tab_previews: true,
            https_only: false,
            gpc: false,
            clear_on_exit: false,
            tracking: "balanced".into(),
            smartscreen: true,
            deny: Default::default(),
            zoom: 1.0,
            underline_links: false,
            reduce_motion: false,
            show_split: true,
            show_memory: true,
            suggest_bookmarks: true,
            suggest_history: true,
            suggest_tabs: true,
        }
    }
}

/// Permissões que dá para negar de uma vez, com o código do motor.
const DENIABLE: [(&str, COREWEBVIEW2_PERMISSION_KIND); 4] = [
    ("notifications", COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS),
    ("geolocation", COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION),
    ("camera", COREWEBVIEW2_PERMISSION_KIND_CAMERA),
    ("microphone", COREWEBVIEW2_PERMISSION_KIND_MICROPHONE),
];

/// Depois de confirmar quem é, não pergunta de novo por este tempo.
const UNLOCK_FOR: Duration = Duration::from_secs(5 * 60);

/// O que só o dono do computador pode fazer.
pub(super) enum OwnerAct {
    Reveal(u64),
    Copy(u64),
    Export,
    TurnOffLock,
}

/// Login enviado por uma página, esperando a resposta "Salvar?".
pub(super) struct PendingLogin {
    origin: String,
    user: String,
    password: String,
    update: Option<u64>,
}

/// Lê uma string do motor (0 = o método falhou).
fn engine_string(f: impl FnOnce(*mut PWSTR) -> windows::core::Result<()>) -> Option<String> {
    let mut p = PWSTR::null();
    f(&mut p).ok().map(|_| take_pwstr(p))
}

/// Abas de uma sessão que valem a pena oferecer de volta.
pub(super) fn web_tabs(s: &crate::model::SessionFile) -> impl Iterator<Item = &crate::model::TabData> {
    s.tabs.iter().filter(|t| !t.pinned && !t.url.is_empty() && !is_internal(&t.url))
}

impl Browser {
    pub(super) fn tr(&self, pt: &'static str, en: &'static str) -> &'static str {
        if self.is_pt() {
            pt
        } else {
            en
        }
    }

    // =====================================================================
    // Preferências
    // =====================================================================

    pub(super) fn set_pref(&mut self, key: &str, value: serde_json::Value) {
        let Ok(mut all) = serde_json::to_value(&self.settings.prefs) else { return };
        if all.get(key).is_none() {
            return eprintln!("preferência desconhecida: {key}");
        }
        // Desligar a proteção das senhas também é coisa do dono.
        if key == "passwords_lock" && value == json!(false) && self.settings.prefs.passwords_lock {
            return self.as_owner(OwnerAct::TurnOffLock);
        }
        all[key] = value;
        match serde_json::from_value::<Prefs>(all) {
            Ok(mut p) => {
                p.zoom = p.zoom.clamp(0.3, 5.0);
                p.ntp_rows = p.ntp_rows.clamp(1, 4);
                self.settings.prefs = p;
                self.apply_prefs();
                self.save_settings();
            }
            Err(e) => eprintln!("valor inválido em {key}: {e}"),
        }
    }

    /// Faz as preferências valerem nas webviews abertas e nos callbacks.
    pub(super) fn apply_prefs(&mut self) {
        let p = self.settings.prefs.clone();
        let deny = DENIABLE.iter().filter(|(n, _)| p.deny.contains(*n)).map(|(_, k)| k.0).collect();
        PAGE_PREFS.with(|c| *c.borrow_mut() = PagePrefs { https_only: p.https_only, gpc: p.gpc, deny });
        let dark = match p.theme.as_str() {
            "dark" => true,
            "light" => false,
            _ => crate::win::system_uses_dark_theme(),
        };
        if dark != self.dark {
            self.dark = dark;
            crate::win::set_dark_frame(self.hwnd, dark);
        }
        if let Some(ui) = &self.ui {
            self.apply_engine_options(&ui.webview, false);
        }
        let ids: Vec<_> = self.views.keys().copied().collect();
        for id in ids {
            self.apply_engine_options(&self.views[&id].webview, true);
            self.apply_zoom(id);
        }
    }

    pub(super) fn apply_engine_options(&self, webview: &ICoreWebView2, page: bool) {
        let p = &self.settings.prefs;
        let options = views::EngineOptions { forms_fill: p.forms_fill, smartscreen: p.smartscreen, theme: &p.theme, tracking: &p.tracking, download_dir: &p.download_dir };
        views::apply_options(webview, &options, page);
    }

    // =====================================================================
    // Arquivos compartilhados entre janelas
    // =====================================================================

    /// Põe um JSON na fila da thread do disco (ver `disk::Disk::write`).
    pub(super) fn store<T: serde::Serialize>(&mut self, name: &'static str, value: &T) {
        match serde_json::to_vec(value) {
            Ok(bytes) => self.disk.write(name, bytes),
            Err(e) => crate::watchdog::note(&format!("{name} não foi gravado: {e}")),
        }
    }

    /// Novidades da thread do disco.
    pub(super) fn disk_news(&mut self) {
        use crate::disk::News;
        while let Some(news) = self.disk.next() {
            match news {
                News::Changed { name, bytes, .. } => self.shared_changed(name, &bytes),
                // A thread do disco continua tentando sozinha.
                News::Failed { name, error } => {
                    crate::watchdog::note(&format!("falha ao gravar {name}: {error}"));
                    let what = match name {
                        "passwords.dat" => self.tr("Ainda não foi possível salvar as senhas:", "Could not save the passwords yet:"),
                        "bookmarks.json" => self.tr("Ainda não foi possível salvar os favoritos:", "Could not save the bookmarks yet:"),
                        "settings.json" => self.tr("Ainda não foi possível salvar as configurações:", "Could not save the settings yet:"),
                        _ => continue,
                    };
                    self.toast(&format!("{what} {error}"));
                }
                News::Missing(gone) => {
                    if gone != self.missing_files {
                        self.missing_files = gone;
                        self.downloads_dirty = true;
                    }
                }
            }
        }
    }

    /// Outra janela do Pluma mudou um arquivo: usa o conteúdo novo.
    fn shared_changed(&mut self, name: &str, bytes: &[u8]) {
        match name {
            "settings.json" => {
                if let Ok(s) = serde_json::from_slice::<Settings>(bytes) {
                    let shield_before = self.shield_settings.clone();
                    let (prefs_before, hidden_before) = (self.settings.prefs.clone(), self.settings.hidden_elements.clone());
                    self.settings = s;
                    if let Some(sh) = self.settings.shield.clone() {
                        self.shield_settings = sh;
                    }
                    if self.shield_settings != shield_before {
                        SHIELD.with(|s| {
                            if let Some(s) = s.borrow_mut().as_mut() {
                                s.set_settings(self.shield_settings.clone());
                            }
                        });
                    }
                    if self.settings.hidden_elements != hidden_before {
                        self.apply_hidden();
                    }
                    if self.settings.prefs != prefs_before {
                        self.apply_prefs();
                    }
                    self.apply_memory_mode();
                }
                self.send_settings();
                self.changed(false);
            }
            "bookmarks.json" => {
                if let Ok(b) = serde_json::from_slice(bytes) {
                    self.bookmarks = b;
                }
                self.send_bookmarks();
                self.changed(false);
            }
            "passwords.dat" => {
                if let Ok(v) = serde_json::from_slice(bytes) {
                    self.vault = v;
                }
            }
            "downloads.json" => {
                if let Ok(items) = serde_json::from_slice(bytes) {
                    self.download_list.refresh(items);
                }
                self.downloads_dirty = true;
            }
            "history.json" => {
                if let Ok(h) = serde_json::from_slice(bytes) {
                    let mine = std::mem::replace(&mut self.history, h);
                    self.history.merge(&mine, &self.history_touched);
                }
            }
            _ => {}
        }
    }

    // =====================================================================
    // Senhas
    // =====================================================================

    /// O arquivo de senhas era de outra conta do Windows (ver `passwords::load`).
    pub(super) fn warn_vault_locked(&self) {
        self.toast(self.tr(
            "As senhas desta pasta são de outra conta ou computador e não podem ser abertas aqui. O arquivo foi guardado na pasta de dados.",
            "The passwords in this folder belong to another account or computer and cannot be opened here. The file was kept in the data folder.",
        ));
    }

    /// A thread do disco cifra antes de gravar.
    fn save_vault(&mut self) {
        let vault = self.vault.clone();
        self.store("passwords.dat", &vault);
    }

    /// Lista para a tela de Senhas: tudo, menos as senhas.
    pub(super) fn send_passwords(&mut self) {
        let hello = self.hello_available();
        let reused = self.vault.reused();
        let items: Vec<_> = self
            .vault
            .items
            .iter()
            .map(|l| {
                json!({ "id": l.id, "origin": l.origin, "user": l.user, "changed": l.changed, "used": l.used,
                    "icon": self.site_icons.get_for_url(&l.origin), "weak": passwords::is_weak(&l.password), "reused": reused.contains(&l.id) })
            })
            .collect();
        self.post_ui(json!({ "type": "passwords", "items": items, "never": self.vault.never, "hello": hello }));
    }

    /// Mensagem do script de logins de uma página. `source` vem do motor: a página não escolhe
    /// de que site ela é.
    pub(super) fn login_message(&mut self, tab: TabId, source: &str, raw: &str) {
        #[derive(Deserialize)]
        struct Msg {
            pluma: String,
            #[serde(default)]
            user: String,
            #[serde(default)]
            pass: String,
            #[serde(default)]
            id: u64,
            #[serde(default)]
            fresh: bool,
        }
        let Ok(m) = serde_json::from_str::<Msg>(raw) else { return };
        let Some(origin) = passwords::origin_of(source) else { return };
        let private = self.model.is_private(tab);
        let prefs = self.settings.prefs.clone();
        match m.pluma.as_str() {
            "login-form" => {
                let found = self.vault.for_origin(&origin);
                let safe = origin.starts_with("https://") || origin.starts_with("http://localhost") || origin.starts_with("http://127.0.0.1");
                // Sozinho, só preenche quando há uma conta e a conexão é segura; senão, oferece a lista.
                let fill = (prefs.passwords_fill && !m.fresh && safe && found.len() == 1).then(|| json!({ "user": found[0].user, "pass": found[0].password }));
                let list: Vec<_> = if prefs.passwords_fill { found.iter().take(20).map(|l| json!({ "id": l.id, "user": l.user })).collect() } else { Vec::new() };
                let suggest = prefs.passwords_suggest && prefs.passwords_save && !private;
                self.login_reply(tab, &origin, json!({ "pluma": "logins", "list": list, "fill": fill, "suggest": suggest }));
            }
            "login-pick" => {
                if let Some(l) = self.vault.usable(m.id, &origin) {
                    self.login_reply(tab, &origin, json!({ "pluma": "login-fill", "user": l.user, "pass": l.password }));
                }
            }
            "login-generate" => self.login_reply(tab, &origin, json!({ "pluma": "login-generated", "pass": passwords::generate() })),
            "login-user" => {
                self.login_users.insert(tab, (origin, m.user));
            }
            "login-submit" if !private => {
                // Login em duas telas: o usuário foi digitado na anterior.
                let user = if m.user.is_empty() {
                    self.login_users.get(&tab).filter(|(o, _)| *o == origin).map(|(_, u)| u.clone()).unwrap_or_default()
                } else {
                    m.user
                };
                self.login_submitted(origin, user, m.pass);
            }
            _ => {}
        }
    }

    /// Responde à página, mas só se a aba ainda estiver no site que pediu.
    fn login_reply(&self, tab: TabId, origin: &str, value: serde_json::Value) {
        if let Some(v) = self.views.get(&tab) {
            if passwords::origin_of(&views::source(&v.webview)).as_deref() == Some(origin) {
                views::post_json(&v.webview, &value.to_string());
            }
        }
    }

    fn login_submitted(&mut self, origin: String, user: String, password: String) {
        let offer = self.vault.offer(&origin, &user, &password);
        if offer == Offer::Nothing {
            // Entrou com uma senha que já está aqui: só marca o uso.
            if let Some(id) = self.vault.for_origin(&origin).iter().find(|l| l.password == password).map(|l| l.id) {
                self.vault.touch(id, storage::unix_now());
                self.save_vault();
            }
            return;
        }
        if !self.settings.prefs.passwords_save {
            return;
        }
        let update = if let Offer::Update(id) = offer { Some(id) } else { None };
        let user = update.and_then(|id| self.vault.get(id)).map_or(user, |l| l.user.clone());
        self.post_ui(json!({ "type": "loginAsk", "site": origin, "user": user, "update": update.is_some() }));
        self.pending_login = Some(PendingLogin { origin, user, password, update });
    }

    /// Resposta à pergunta "Salvar a senha?".
    pub(super) fn login_answer(&mut self, action: &str, user: &str) {
        let Some(p) = self.pending_login.take() else { return };
        match action {
            "save" => {
                let now = storage::unix_now();
                let ok = match p.update {
                    Some(id) if p.user == user => self.vault.edit(id, user, &p.password, now),
                    _ => self.vault.put(&p.origin, user, &p.password, now).is_some(),
                };
                if ok {
                    self.save_vault();
                    self.send_passwords();
                }
            }
            "never" => {
                self.vault.never.insert(p.origin);
                self.save_vault();
            }
            _ => {}
        }
    }

    pub(super) fn password_save(&mut self, id: u64, site: &str, user: &str, password: &str) {
        let now = storage::unix_now();
        let site = if site.contains("://") { site.to_string() } else { format!("https://{site}") };
        let ok = if id == 0 { self.vault.put(&site, user, password, now).is_some() } else { self.vault.edit(id, user, password, now) };
        if ok {
            self.save_vault();
        } else {
            self.toast(self.tr("Confira o endereço do site e a senha.", "Check the site address and the password."));
        }
        self.send_passwords();
    }

    pub(super) fn password_remove(&mut self, id: u64) {
        self.vault.remove(id);
        self.save_vault();
        self.send_passwords();
    }

    pub(super) fn password_never_remove(&mut self, site: &str) {
        self.vault.never.remove(site);
        self.save_vault();
        self.send_passwords();
    }

    pub(super) fn passwords_import(&mut self) {
        let title = self.tr("Escolha o arquivo de senhas (CSV)", "Choose the passwords file (CSV)");
        let Some(path) = views::pick_file(self.hwnd, title, "CSV", "*.csv") else { return };
        let text = std::fs::read(&path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        self.passwords_import_text(&text);
    }

    pub(super) fn passwords_import_text(&mut self, text: &str) {
        match self.vault.import_csv(text, storage::unix_now()) {
            Some((new, updated)) => {
                self.save_vault();
                self.send_passwords();
                self.toast(&if self.is_pt() {
                    format!("{new} senha(s) importada(s), {updated} atualizada(s). O arquivo CSV não é protegido: apague-o agora.")
                } else {
                    format!("{new} password(s) imported, {updated} updated. The CSV file is not protected: delete it now.")
                });
            }
            None => self.toast(self.tr("Esse arquivo não é uma lista de senhas em CSV.", "That file is not a CSV password list.")),
        }
    }

    /// Faz `act` já, ou depois de o Windows confirmar quem está no computador.
    pub(super) fn as_owner(&mut self, act: OwnerAct) {
        let unlocked = self.unlocked_until.is_some_and(|t| t > Instant::now());
        // Sem PIN, rosto ou digital configurados não há o que pedir (a tela de Senhas avisa).
        if !self.settings.prefs.passwords_lock || unlocked || !self.hello_available() {
            return self.owner_act(act);
        }
        let asking = self.owner_pending.replace(act).is_some();
        if !asking {
            auth::ask(self.hwnd, self.tr("Confirme que é você para o Pluma mostrar suas senhas.", "Confirm it is you so Pluma can show your passwords."));
        }
    }

    pub(super) fn hello_available(&mut self) -> bool {
        *self.hello.get_or_insert_with(auth::available)
    }

    pub(super) fn auth_done(&mut self, ok: bool) {
        let Some(act) = self.owner_pending.take() else { return };
        if ok {
            self.unlocked_until = Some(Instant::now() + UNLOCK_FOR);
            self.owner_act(act);
        } else {
            self.send_settings(); // um interruptor pode ter ficado na posição errada
        }
    }

    fn owner_act(&mut self, act: OwnerAct) {
        match act {
            OwnerAct::Reveal(id) => {
                if let Some(l) = self.vault.get(id) {
                    self.post_ui(json!({ "type": "password", "id": id, "password": l.password }));
                }
            }
            OwnerAct::Copy(id) => {
                let ok = self.vault.get(id).is_some_and(|l| auth::copy_secret(self.hwnd, &l.password));
                self.post_ui(json!({ "type": "passwordCopied", "id": id, "ok": ok }));
            }
            OwnerAct::Export => {
                let Some(path) = views::pick_save(self.hwnd, self.tr("senhas-pluma.csv", "pluma-passwords.csv"), "") else { return };
                let ok = std::fs::write(&path, self.vault.to_csv()).is_ok();
                self.toast(if ok {
                    self.tr("Senhas exportadas. O arquivo não é protegido: quem abrir verá tudo.", "Passwords exported. The file is not protected: anyone who opens it sees everything.")
                } else {
                    self.tr("Não foi possível gravar o arquivo.", "Could not write the file.")
                });
            }
            OwnerAct::TurnOffLock => {
                self.settings.prefs.passwords_lock = false;
                self.save_settings();
            }
        }
    }

    // =====================================================================
    // Downloads
    // =====================================================================

    pub(super) fn download_starting(&mut self, tab: TabId, args: ICoreWebView2DownloadStartingEventArgs, deferral: ICoreWebView2Deferral) {
        if let Err(e) = self.register_download(tab, &args) {
            eprintln!("download: {e}");
        }
        unsafe {
            let _ = deferral.Complete();
        }
        // A aba aberta só para baixar nunca mostra nada: fecha já (a página fica escondida até o fim).
        let blank = self.views.get(&tab).is_some_and(|v| matches!(views::source(&v.webview).as_str(), "" | "about:blank"));
        if blank && self.model.tabs.len() > 1 {
            return self.close_tab(tab);
        }
        // O endereço digitado era de um arquivo: a aba continua na página em que estava.
        let page = self.views.get(&tab).map(|v| views::source(&v.webview)).filter(|u| u.starts_with("http"));
        if let (Some(page), Some(t)) = (page, self.model.tab_mut(tab)) {
            if t.data.url != page {
                t.data.url = page;
                t.loading = false;
                self.changed(true);
            }
        }
    }

    /// A aba tem download em andamento ou pausado?
    pub(super) fn has_running_download(&self, tab: TabId) -> bool {
        self.download_ops.iter().any(|(id, (t, _))| *t == tab && self.download_list.items.iter().any(|d| d.id == *id && d.running()))
    }

    /// Aba fechada no meio de um download: some da tela e fica muda, mas a página continua viva.
    pub(super) fn park_view(&mut self, tab: TabId, v: super::View) {
        unsafe {
            let _ = v.controller.SetIsVisible(false);
            if let Ok(w8) = v.webview.cast::<ICoreWebView2_8>() {
                let _ = w8.SetIsMuted(true);
            }
        }
        self.parked.insert(tab, v);
    }

    /// Fechar a janela com downloads em andamento: pergunta antes (true = perguntou).
    pub(super) fn confirm_close_downloads(&mut self) -> bool {
        let n = self.download_list.items.iter().filter(|d| d.running() && self.download_ops.contains_key(&d.id)).count();
        if n == 0 {
            return false;
        }
        // Fechada pela barra de tarefas estando minimizada: volta ao tamanho normal para mostrar a pergunta.
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::{IsIconic, ShowWindow, SW_RESTORE};
            if IsIconic(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_RESTORE);
            }
        }
        self.post_ui(json!({ "type": "askCloseDownloads", "count": n }));
        true
    }

    pub(super) fn ask_many_downloads(&mut self, _tab: TabId, args: ICoreWebView2PermissionRequestedEventArgs, deferral: ICoreWebView2Deferral) {
        let url = engine_string(|p| unsafe { args.Uri(p) }).unwrap_or_default();
        let id = self.many_asks.keys().max().map_or(1, |m| m + 1);
        self.many_asks.insert(id, (args, deferral));
        // O nome do site como aparece na barra (localhost:8080 inclusive).
        let host = url.split_once("://").and_then(|(_, r)| r.split(['/', '?', '#']).next()).map(|h| h.rsplit('@').next().unwrap_or(h)).unwrap_or(&url);
        self.post_ui(json!({ "type": "askManyDownloads", "id": id, "host": host.strip_prefix("www.").unwrap_or(host) }));
    }

    /// `allow`: Some = resposta (fica lembrada para o site, como no Chrome); None = fechou sem responder.
    pub(super) fn answer_many_downloads(&mut self, id: u64, allow: Option<bool>) {
        let Some((args, deferral)) = self.many_asks.remove(&id) else { return };
        unsafe {
            let state = if allow == Some(true) { COREWEBVIEW2_PERMISSION_STATE_ALLOW } else { COREWEBVIEW2_PERMISSION_STATE_DENY };
            let _ = args.SetState(state);
            if allow.is_none() {
                if let Ok(a3) = args.cast::<ICoreWebView2PermissionRequestedEventArgs3>() {
                    let _ = a3.SetSavesInProfile(false);
                }
            }
            let _ = deferral.Complete();
        }
    }

    /// Progresso de todos os downloads desta janela na barra de tarefas do Windows.
    pub(super) fn update_taskbar(&mut self) {
        let run: Vec<_> = self.download_list.items.iter().filter(|d| d.running() && self.download_ops.contains_key(&d.id)).collect();
        if run.is_empty() {
            if std::mem::take(&mut self.taskbar_busy) {
                views::taskbar_progress(self.hwnd, None);
            }
            return;
        }
        self.taskbar_busy = true;
        let paused = run.iter().all(|d| d.state == State::Paused);
        let p = if run.iter().all(|d| d.total > 0) {
            Some((run.iter().map(|d| d.received.max(0) as u64).sum(), run.iter().map(|d| d.total as u64).sum(), paused))
        } else {
            None
        };
        views::taskbar_progress(self.hwnd, Some(p));
    }

    fn register_download(&mut self, tab: TabId, args: &ICoreWebView2DownloadStartingEventArgs) -> windows::core::Result<()> {
        let op = unsafe { args.DownloadOperation()? };
        let mut path = engine_string(|p| unsafe { args.ResultFilePath(p) }).unwrap_or_default();
        if self.settings.prefs.download_ask {
            let file = Path::new(&path);
            let part = |p: Option<&std::ffi::OsStr>| p.map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let (name, folder) = (part(file.file_name()), part(file.parent().map(Path::as_os_str)));
            let Some(chosen) = views::pick_save(self.hwnd, &name, &folder) else { return unsafe { args.SetCancel(true) } };
            let w = wide(&chosen);
            unsafe { args.SetResultFilePath(PCWSTR(w.as_ptr()))? };
            path = chosen;
        }
        let url = engine_string(|p| unsafe { op.Uri(p) }).unwrap_or_default();
        let (_, total, ..) = views::download_status(&op);
        let now = storage::unix_now();
        let id = self.download_list.next_id(now);
        let mut item = downloads::Item::new(id, url, path, total, now, self.model.is_private(tab));
        item.page = self.model.tab(tab).map(|t| t.data.url.clone()).filter(|u| u.starts_with("http")).unwrap_or_default();
        self.download_list.items.push(item);
        views::watch_download(&op, id);
        self.download_ops.insert(id, (tab, op));
        self.count_downloads(tab);
        self.downloads_dirty = true;
        self.post_ui(json!({ "type": "downloadStarted" }));
        Ok(())
    }

    /// Aba com download em andamento não dorme; a já fechada é encerrada quando os downloads acabam.
    fn count_downloads(&mut self, tab: TabId) {
        let busy = self.has_running_download(tab);
        if let Some(t) = self.model.tab_mut(tab) {
            t.downloading = busy;
        }
        if !busy {
            if let Some(v) = self.parked.remove(&tab) {
                // Sem a página, "Continuar" não funcionaria mais: a lista oferece "Baixar de novo".
                self.download_ops.retain(|_, (t, _)| *t != tab);
                unsafe {
                    let _ = v.controller.Close();
                }
            }
        }
    }

    pub(super) fn download_changed(&mut self, id: u64) {
        let Some((tab, op)) = self.download_ops.get(&id).cloned() else { return };
        let (got, total, state, why, can) = views::download_status(&op);
        let Some(item) = self.download_list.get_mut(id) else { return };
        item.progress(got);
        item.total = total;
        item.can_resume = can;
        item.state = match state {
            COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED => State::Done,
            COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED => match why {
                COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED => State::Paused,
                COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_SHUTDOWN => State::Canceled,
                COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_MALICIOUS
                | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_BLOCKED_BY_POLICY
                | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_SECURITY_CHECK_FAILED => State::Blocked,
                _ => State::Failed,
            },
            _ => State::Active,
        };
        let (running, resumable) = (item.running(), item.state == State::Failed && can);
        if !running && item.ended == 0 {
            item.ended = storage::unix_now();
        }
        self.downloads_dirty = true;
        if !running {
            // Interrompido pela rede mas retomável: guarda o objeto para "Continuar".
            if !resumable {
                self.download_ops.remove(&id);
            }
            self.save_downloads();
            self.count_downloads(tab);
        }
    }

    fn save_downloads(&mut self) {
        let finished = self.download_list.finished();
        self.store("downloads.json", &finished);
    }

    /// Os arquivos da lista ainda existem? A resposta chega em `News::Missing`.
    pub(super) fn look_downloads(&self) {
        self.missing_asked.set(Some(Instant::now()));
        self.disk.look(self.download_list.items.iter().filter(|d| d.state == State::Done).map(|d| d.path.clone()).collect());
    }

    pub(super) fn send_downloads(&self) {
        // Ver se os arquivos ainda existem é com a thread do disco; se algo mudar, a lista vai de novo.
        // (Com download em andamento, isto roda várias vezes por segundo.)
        if self.missing_asked.get().is_none_or(|t| t.elapsed() > Duration::from_secs(3)) {
            self.look_downloads();
        }
        let items: Vec<_> = self
            .download_list
            .items
            .iter()
            .map(|d| {
                let mut v = serde_json::to_value(d).unwrap_or_default();
                v["name"] = json!(d.name());
                v["speed"] = json!(d.speed as u64);
                v["missing"] = json!(d.state == State::Done && self.missing_files.contains(&d.path));
                // Ainda dá para pausar, cancelar ou continuar (o objeto do motor está aqui).
                v["live"] = json!(self.download_ops.contains_key(&d.id));
                v["program"] = json!(downloads::runs_code(&d.path));
                v
            })
            .collect();
        self.post_ui(json!({ "type": "downloads", "items": items }));
    }

    /// Manda o Windows abrir um arquivo ou pasta.
    pub(super) fn shell_open(&self, file: &str, args: Option<&str>) -> bool {
        use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
        let (f, a) = (wide(file), args.map(wide));
        let args = a.as_ref().map_or(PCWSTR::null(), |a| PCWSTR(a.as_ptr()));
        unsafe { ShellExecuteW(Some(self.hwnd), w!("open"), PCWSTR(f.as_ptr()), args, None, SW_SHOWNORMAL).0 as isize > 32 }
    }

    pub(super) fn download_action(&mut self, id: u64, action: &str) {
        let op = self.download_ops.get(&id).map(|(_, o)| o.clone());
        let item = self.download_list.items.iter().find(|d| d.id == id).cloned();
        match (action, op, item) {
            ("pause", Some(op), _) => unsafe {
                let _ = op.Pause();
            },
            ("resume", Some(op), _) => unsafe {
                let _ = op.Resume();
            },
            ("cancel", Some(op), _) => unsafe {
                let _ = op.Cancel();
            },
            ("open", _, Some(d)) if d.state == State::Done => {
                if !self.shell_open(&d.path, None) {
                    self.toast(self.tr("Não foi possível abrir: o arquivo foi movido ou nenhum programa abre esse tipo.", "Could not open: the file was moved or no app opens this type."));
                }
            }
            ("show", _, Some(d)) => {
                if Path::new(&d.path).exists() {
                    self.shell_open("explorer.exe", Some(&format!("/select,\"{}\"", d.path)));
                } else {
                    self.shell_open(&self.download_dir(), None);
                }
            }
            ("retry", _, Some(d)) if !d.running() => {
                self.download_ops.remove(&id);
                self.download_list.items.retain(|x| x.id != id);
                self.save_downloads();
                self.download_again(&d.url);
            }
            ("delete", op, Some(d)) => {
                if let Some(op) = op.filter(|_| d.running()) {
                    unsafe {
                        let _ = op.Cancel();
                    }
                }
                let gone = !Path::new(&d.path).exists() || downloads::to_recycle_bin(&d.path);
                if gone {
                    self.download_ops.remove(&id);
                    self.download_list.items.retain(|x| x.id != id);
                    self.save_downloads();
                    if d.state == State::Done {
                        self.toast(self.tr("Arquivo enviado para a Lixeira.", "File moved to the Recycle Bin."));
                    }
                } else {
                    self.toast(self.tr("Não foi possível excluir: o arquivo está aberto em outro programa.", "Could not delete: the file is open in another app."));
                }
            }
            ("copy", _, Some(d)) => {
                if crate::auth::copy_text(self.hwnd, &d.url, false) {
                    self.toast(self.tr("Link copiado.", "Link copied."));
                }
            }
            ("page", _, Some(d)) => {
                let url = if d.page.is_empty() { d.url.clone() } else { d.page.clone() };
                if url.starts_with("http") {
                    let now = self.now();
                    let after = self.model.active_tab();
                    let id = self.model.open_tab(&url, after, true, now);
                    self.create_view(id);
                    self.changed(true);
                }
            }
            ("remove", _, Some(d)) if !d.running() => {
                self.download_ops.remove(&id);
                self.download_list.items.retain(|x| x.id != id);
                self.save_downloads();
            }
            ("clear", _, _) => {
                self.download_list.items.retain(|d| d.running());
                self.save_downloads();
            }
            ("folder", _, _) => {
                self.shell_open(&self.download_dir(), None);
            }
            _ => {}
        }
        self.downloads_dirty = true;
    }

    fn download_again(&mut self, url: &str) {
        if url.starts_with("http") {
            let now = self.now();
            let after = self.model.active_tab();
            let id = self.model.open_tab(url, after, false, now);
            self.create_view(id);
            self.changed(true);
        }
    }

    pub(super) fn download_dir(&self) -> String {
        if !self.settings.prefs.download_dir.is_empty() {
            return self.settings.prefs.download_dir.clone();
        }
        let profile = self.ui.as_ref().and_then(|u| views::profile(&u.webview));
        profile.and_then(|p| engine_string(|s| unsafe { p.DefaultDownloadFolderPath(s) })).unwrap_or_default()
    }

    pub(super) fn pick_download_dir(&mut self) {
        if let Some(dir) = views::pick_folder(self.hwnd, self.tr("Onde salvar os downloads", "Where to save downloads")) {
            self.set_pref("download_dir", json!(dir));
        }
    }

    // =====================================================================
    // Histórico e dados de navegação
    // =====================================================================

    pub(super) fn send_history_page(&self, q: &str, limit: usize, menu: bool) {
        let (items, more) = self.history.recent(q, limit.min(2_000));
        let items: Vec<_> = items
            .into_iter()
            .map(|e| json!({ "url": e.url, "title": e.title, "at": e.last_visit, "host": site_icons::host_key(&e.url), "icon": self.site_icons.get_for_url(&e.url) }))
            .collect();
        self.post_ui(json!({ "type": "historyList", "items": items, "more": more, "menu": menu, "q": q }));
    }

    /// `what`: "history", "downloads", "site", "cache", "forms". `hours` 0 = tudo.
    pub(super) fn clear_data(&mut self, what: &[String], hours: u32) {
        let has = |k: &str| what.iter().any(|w| w == k);
        let now = storage::unix_now();
        let since = if hours == 0 { 0 } else { now.saturating_sub(hours as u64 * 3600) };
        if has("history") {
            self.forget_previous();
            self.history.remove_since(since);
            self.history_touched.clear();
            self.save_history();
            self.disk.remove("history.json.estragado");
            self.send_settings();
            self.send_top_sites();
        }
        if has("downloads") {
            self.download_list.items.retain(|d| d.running() || d.started < since);
            self.save_downloads();
            self.downloads_dirty = true;
        }
        let kinds = views::ClearKinds { site_data: has("site"), cache: has("cache"), forms: has("forms") };
        if !self.clear_engine(kinds, since, false) {
            self.toast(self.tr("Dados apagados.", "Data cleared."));
        }
    }

    /// Apaga dados do motor em cada perfil aberto. true = há resposta a esperar (`DataCleared`).
    pub(super) fn clear_engine(&self, kinds: views::ClearKinds, since: u64, exit: bool) -> bool {
        let until = storage::unix_now() as f64 + 60.0;
        let mut seen = HashSet::new();
        let mut waiting = false;
        for v in self.ui.iter().chain(self.views.values()) {
            let name = views::profile(&v.webview).and_then(|p| engine_string(|s| unsafe { p.ProfileName(s) })).unwrap_or_default();
            if seen.insert(name) {
                waiting |= views::clear_data(&v.webview, kinds, since as f64, until, exit);
            }
        }
        waiting
    }

    pub(super) fn data_cleared(&mut self, exit: bool) {
        if exit {
            return self.finish_closing();
        }
        self.toast(self.tr("Dados apagados.", "Data cleared."));
    }

    // =====================================================================
    // Página: zoom, tela cheia, https, links
    // =====================================================================

    fn zoom_for(&self, id: TabId) -> f64 {
        let key = self.model.tab(id).map(|t| shield::site_key(&t.data.url)).unwrap_or_default();
        self.settings.site_zoom.get(&key).copied().unwrap_or(self.settings.prefs.zoom)
    }

    fn zoom_of(&self, id: TabId) -> Option<f64> {
        let v = self.views.get(&id)?;
        let mut z = 1.0;
        unsafe { v.controller.ZoomFactor(&mut z) }.ok().map(|_| z)
    }

    fn set_zoom(&self, id: TabId, z: f64) {
        if let Some(v) = self.views.get(&id) {
            unsafe {
                let _ = v.controller.SetZoomFactor(z);
            }
        }
    }

    /// Zoom do site desta aba (ou o padrão).
    pub(super) fn apply_zoom(&self, id: TabId) {
        let z = self.zoom_for(id);
        if self.zoom_of(id).is_some_and(|now| (now - z).abs() > 0.001) {
            self.set_zoom(id, z);
        }
    }

    /// O zoom mudou na página (Ctrl+roda, Ctrl e +): lembra para o site.
    pub(super) fn zoom_changed(&mut self, id: TabId, z: f64) {
        self.changed(false);
        // Enquanto carrega, a mudança é do motor (ou nossa), não do usuário.
        if self.model.tab(id).is_some_and(|t| !t.loading) {
            self.remember_zoom(id, z);
        }
    }

    fn remember_zoom(&mut self, id: TabId, z: f64) {
        let Some(t) = self.model.tab(id).filter(|t| t.data.url.starts_with("http")) else { return };
        let key = shield::site_key(&t.data.url);
        if self.model.is_private(id) || (z - self.zoom_for(id)).abs() < 0.001 {
            return;
        }
        if (z - self.settings.prefs.zoom).abs() < 0.001 {
            self.settings.site_zoom.remove(&key);
        } else {
            self.settings.site_zoom.insert(key.clone(), z);
        }
        self.write_settings();
        // As outras abas do mesmo site acompanham.
        let same: Vec<_> = self.model.tabs.iter().filter(|t| t.data.id != id && shield::site_key(&t.data.url) == key).map(|t| t.data.id).collect();
        for other in same {
            self.apply_zoom(other);
        }
    }

    /// Botões − e + do menu; 0 = volta ao padrão.
    pub(super) fn zoom_step(&mut self, step: i32) {
        const STEPS: [f64; 16] = [0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0];
        let Some(id) = self.model.active_tab() else { return };
        let Some(now) = self.zoom_of(id) else { return };
        let z = match step {
            0 => self.settings.prefs.zoom,
            s if s > 0 => STEPS.iter().copied().find(|z| *z > now + 0.01).unwrap_or(5.0),
            _ => STEPS.iter().rev().copied().find(|z| *z < now - 0.01).unwrap_or(0.25),
        };
        self.set_zoom(id, z);
        // O motor não avisa das mudanças feitas por nós.
        self.remember_zoom(id, z);
        self.changed(false);
    }

    pub(super) fn active_zoom(&self) -> u32 {
        let z = self.model.active_tab().and_then(|id| self.zoom_of(id)).unwrap_or(self.settings.prefs.zoom);
        (z * 100.0).round() as u32
    }

    /// F11. Só faz sentido com uma página aberta (a Nova aba é da interface).
    pub(super) fn toggle_fullscreen(&mut self) {
        if self.fullscreen.is_some() {
            return self.exit_fullscreen();
        }
        if let Some(id) = self.model.active_tab().filter(|id| self.views.contains_key(id)) {
            self.fullscreen = Some(id);
            self.set_window_fullscreen(true);
            self.layout();
            self.focus_active();
        }
    }

    /// "Somente HTTPS": abre a versão segura; se o site insiste em http, pergunta.
    pub(super) fn upgrade(&mut self, tab: TabId, url: String, again: bool) {
        if again {
            self.insecure.remove(&tab);
            if let Some(t) = self.model.tab_mut(tab) {
                t.loading = false;
            }
            self.post_ui(json!({ "type": "insecure", "url": url }));
            return self.changed(false);
        }
        let secure = url.replacen("http://", "https://", 1);
        self.insecure.insert(tab, url);
        if let Some(v) = self.views.get(&tab) {
            views::navigate(&v.webview, &secure);
        }
    }

    pub(super) fn open_insecure(&mut self, url: &str) {
        if let Some(h) = shield::host_of(url) {
            HTTP_OK.with(|s| s.borrow_mut().insert(h.to_string()));
        }
        if let Some(id) = self.model.active_tab() {
            NAV_BLOCKED.with(|m| m.borrow_mut().remove(&id));
        }
        self.open_url(url, false);
    }

    /// Ajustes de leitura que valem em todas as páginas.
    pub(super) fn page_extras(&self, id: TabId) {
        if let (true, Some(v)) = (self.settings.prefs.underline_links, self.views.get(&id)) {
            views::exec(
                &v.webview,
                "{const s=new CSSStyleSheet();s.replaceSync('a[href]{text-decoration:underline!important}');document.adoptedStyleSheets=[...document.adoptedStyleSheets,s]}",
            );
        }
    }

    // =====================================================================
    // Sessão anterior
    // =====================================================================

    /// Pergunta se o usuário quer de volta as abas de antes do fechamento inesperado.
    pub(super) fn offer_restore(&self) {
        let Some(s) = self.previous.as_ref().filter(|_| self.restore_asking) else { return };
        let tabs: Vec<_> = web_tabs(s).collect();
        let items: Vec<_> = tabs.iter().take(6).map(|t| json!({ "title": t.title, "url": t.url, "icon": t.favicon })).collect();
        self.post_ui(json!({ "type": "restoreOffer", "count": tabs.len(), "items": items }));
    }

    pub(super) fn restore_answer(&mut self, restore: bool) {
        self.restore_asking = false;
        self.session_dirty = true;
        if !restore {
            return; // continua disponível em Histórico › Restaurar sessão anterior
        }
        let Some(s) = self.previous.take() else { return };
        self.disk.remove(storage::PREVIOUS);
        let now = self.now();
        let empty = self.model.active_tab().filter(|id| self.model.tab(*id).is_some_and(|t| t.data.url.is_empty()));
        if let Some(show) = self.model.restore(s, now) {
            for t in &self.model.tabs {
                if let Some(data) = &t.data.favicon {
                    self.post_ui(json!({ "type": "favicon", "id": t.data.id, "data": data }));
                }
            }
            if let Some(ws) = self.model.tab(show).map(|t| t.data.workspace).filter(|w| *w != self.model.active_workspace) {
                self.switch_workspace(ws);
            }
            self.activate(show);
            if let Some(id) = empty {
                self.close_tab(id);
            }
        }
        self.changed(true);
    }

    pub(super) fn bookmark_all(&mut self, title: &str) {
        let tabs: Vec<_> = self.model.tabs_in(self.model.active_workspace).into_iter().filter_map(|id| self.model.tab(id)).map(|t| t.data.clone()).filter(|t| t.url.starts_with("http")).collect();
        if tabs.is_empty() {
            return self.toast(self.tr("Nenhuma página aberta para salvar.", "No open pages to save."));
        }
        let folder = self.bookmarks.add_folder(title, crate::bookmarks::BAR);
        for t in &tabs {
            self.bookmarks.add(if t.title.is_empty() { &t.url } else { &t.title }, &t.url, folder);
        }
        self.save_bookmarks();
        self.request_missing_icons();
        self.toast(&format!("{} {title}", self.tr("Abas salvas na barra de favoritos, na pasta", "Tabs saved to the bookmarks bar, in the folder")));
    }

    /// Esquece as abas da vez anterior (limpeza do histórico).
    pub(super) fn forget_previous(&mut self) {
        self.previous = None;
        self.restore_asking = false;
        self.disk.remove(storage::PREVIOUS);
        self.changed(true);
    }

    // =====================================================================
    // Janelas e páginas internas
    // =====================================================================

    /// Nova janela: outro processo do Pluma, com o mesmo motor (logins e cache são os mesmos).
    pub(super) fn new_window(&self, private: bool) {
        // O motor só é compartilhado se for pedido exatamente com as mesmas opções.
        let spawned = std::env::current_exe().and_then(|exe| {
            std::process::Command::new(exe)
                .arg(if private { "--private-window" } else { "--new-window" })
                .arg(format!("--engine-lang={}", self.engine.0))
                .arg(format!("--engine-args={}", self.engine.1))
                .spawn()
        });
        if let Err(e) = spawned {
            self.toast(&format!("{} {e}", self.tr("Não foi possível abrir a janela:", "Could not open the window:")));
        }
    }

    /// Abre (ou reaproveita) a aba de uma página interna: "settings", "history", "downloads", "passwords".
    pub(super) fn open_internal(&mut self, page: &str) {
        let title = match page {
            "history" => self.tr("Histórico", "History"),
            "downloads" => "Downloads",
            "passwords" => self.tr("Senhas", "Passwords"),
            _ => self.tr("Configurações", "Settings"),
        };
        let url = format!("pluma://{page}");
        let ws = self.model.active_workspace;
        let is = |b: &Browser, id: TabId, url: &str| b.model.tab(id).is_some_and(|t| t.data.url == url);
        let existing = self.model.tabs_in(ws).into_iter().find(|id| is(self, *id, &url));
        let active = self.model.active_tab();
        // Numa "Nova aba" vazia, usa ela mesma.
        let empty = active.filter(|id| is(self, *id, ""));
        let now = self.now();
        let id = match existing.or(empty) {
            Some(id) => id,
            None => self.model.open_tab(&url, active, false, now),
        };
        if let Some(t) = self.model.tab_mut(id) {
            t.data.title = title.into();
            t.data.url = url;
        }
        self.activate(id);
        self.refresh_internal();
        self.changed(true);
    }

    /// Manda os dados da página interna que está na tela.
    pub(super) fn refresh_internal(&mut self) {
        match self.active_url().as_deref() {
            Some("pluma://history") => self.send_history_page("", 200, false),
            Some("pluma://downloads") => self.send_downloads(),
            Some("pluma://passwords") => self.send_passwords(),
            Some(u) if is_internal(u) => self.send_settings(),
            _ => {}
        }
    }

    pub(super) fn is_extra_window(&self) -> bool {
        self.mode != WindowMode::Main
    }
}
