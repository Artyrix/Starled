//! Windows : LED par WinUSB, boutons par HID.
//!
//! L'interface des LED (MI_01) peut déjà utiliser tmhbulk. `autoriser` lui associe WinUSB, le
//! pilote générique fourni et signé par Microsoft ; `defaire` le retire. Le joystick lui-même
//! (MI_00) n'est jamais touché.
use crate::{
    entrees::{part, Geste, AXES, CHAPEAU},
    usb::Cote,
};
use std::{
    env, ffi::OsString, fs, io,
    mem::{size_of, zeroed},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    ptr::{null, null_mut},
};
use windows_sys::{
    core::GUID,
    Win32::{
        Devices::{
            DeviceAndDriverInstallation::*,
            HumanInterfaceDevice::*,
            Usb::{WinUsb_Free, WinUsb_Initialize, WinUsb_ReadPipe, WinUsb_ResetPipe, WinUsb_SetPipePolicy, WinUsb_WritePipe, PIPE_TRANSFER_TIMEOUT, WINUSB_INTERFACE_HANDLE},
        },
        Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE},
        Storage::FileSystem::*,
        System::{
            Diagnostics::ToolHelp::*,
            Registry::*,
            Services::*,
            Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE},
        },
        UI::Shell::{IsUserAnAdmin, ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW},
    },
};

const EP_OUT: u8 = 0x02;
const EP_IN: u8 = 0x82;
/// Classe « Périphériques USB », celle de WinUSB.
const CLASSE_USB: &str = "{88BAE032-5A81-49F0-BC3D-A4FF138216D6}";
/// Identifiant que Starled donne à l'interface des LED pour la retrouver.
const NOTRE_GUID: &str = "{5B0C0F6E-7D0B-4B5C-9E0A-53C6A1F0D7E2}";
const SANS_FENETRE: u32 = 0x0800_0000;

fn large(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn etroit(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())])
}

fn guid(s: &str) -> Option<GUID> {
    let h: String = s.chars().filter(|c| !"{}-".contains(*c)).collect();
    (h.len() == 32).then(|| u128::from_str_radix(&h, 16).ok().map(GUID::from_u128)).flatten()
}

fn echec<T>(quoi: &str) -> Result<T, String> {
    Err(format!("{quoi} : {}", io::Error::last_os_error()))
}

struct Liste(HDEVINFO);

impl Drop for Liste {
    fn drop(&mut self) {
        // SAFETY: liste ouverte par SetupDiGetClassDevsW, détruite une seule fois.
        unsafe { SetupDiDestroyDeviceInfoList(self.0) };
    }
}

struct Appareil {
    cote: Cote,
    id: String,
    info: SP_DEVINFO_DATA,
}

/// Les interfaces LED des sticks. `absents` : aussi celles que Windows retient sans qu'elles soient branchées.
fn interfaces(absents: bool) -> Result<(Liste, Vec<Appareil>), String> {
    let mut v = Vec::new();
    // SAFETY: chaînes terminées par zéro, structures à la taille annoncée, vivantes pendant les appels.
    unsafe {
        let l = SetupDiGetClassDevsW(null(), large("USB").as_ptr(), null_mut(), DIGCF_ALLCLASSES | if absents { 0 } else { DIGCF_PRESENT });
        if l == INVALID_HANDLE_VALUE as HDEVINFO {
            return echec("liste des périphériques");
        }
        let l = Liste(l);
        let mut info: SP_DEVINFO_DATA = zeroed();
        info.cbSize = size_of::<SP_DEVINFO_DATA>() as u32;
        let mut i = 0;
        while SetupDiEnumDeviceInfo(l.0, i, &mut info) != 0 {
            i += 1;
            let mut b = [0u16; 512];
            if SetupDiGetDeviceInstanceIdW(l.0, &info, b.as_mut_ptr(), b.len() as u32, null_mut()) == 0 {
                continue;
            }
            let id = etroit(&b);
            for cote in [Cote::Gauche, Cote::Droite] {
                if id.to_lowercase().starts_with(&format!("usb\\vid_044f&pid_{}&mi_01", cote.pid())) {
                    v.push(Appareil { cote, id: id.clone(), info });
                }
            }
        }
        Ok((l, v))
    }
}

fn pilote(l: &Liste, a: &Appareil) -> String {
    let mut b = [0u16; 128];
    // SAFETY: tampon de la taille annoncée en octets.
    let ok = unsafe { SetupDiGetDeviceRegistryPropertyW(l.0, &a.info, SPDRP_SERVICE, null_mut(), b.as_mut_ptr().cast(), size_of_val(&b) as u32, null_mut()) };
    if ok == 0 { String::new() } else { etroit(&b) }
}

fn cle(id: &str) -> Vec<u16> {
    large(&format!("SYSTEM\\CurrentControlSet\\Enum\\{id}\\Device Parameters"))
}

/// Identifiants déjà posés sur l'interface, par Starled ou par un autre outil.
fn guids(id: &str) -> Vec<String> {
    let mut b = [0u16; 512];
    for nom in ["DeviceInterfaceGUIDs", "DeviceInterfaceGUID"] {
        let mut n = size_of_val(&b) as u32;
        // SAFETY: tampon de `n` octets, chaînes terminées par zéro.
        let r = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, cle(id).as_ptr(), large(nom).as_ptr(), RRF_RT_REG_SZ | RRF_RT_REG_MULTI_SZ, null_mut(), b.as_mut_ptr().cast(), &mut n) };
        if r == 0 {
            let l: Vec<String> = b[..n as usize / 2].split(|c| *c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect();
            if !l.is_empty() {
                return l;
            }
        }
    }
    Vec::new()
}

fn acces(a: &Appareil) -> Option<Vec<u16>> {
    for g in guids(&a.id).iter().filter_map(|g| guid(g)) {
        let id = large(&a.id);
        let mut n = 0;
        // SAFETY: `n` est la taille demandée juste avant, le tampon la respecte.
        unsafe {
            if CM_Get_Device_Interface_List_SizeW(&mut n, &g, id.as_ptr(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT) != CR_SUCCESS || n < 2 {
                continue;
            }
            let mut b = vec![0u16; n as usize];
            if CM_Get_Device_Interface_ListW(&g, id.as_ptr(), b.as_mut_ptr(), n, CM_GET_DEVICE_INTERFACE_LIST_PRESENT) == CR_SUCCESS && b[0] != 0 {
                let fin = b.iter().position(|c| *c == 0).unwrap_or(b.len() - 1);
                b.truncate(fin + 1);
                return Some(b);
            }
        }
    }
    None
}

/// Windows ne dit rien d'utile sans droits : seules les déconnexions répétées sont repérées.
pub fn alimentation(_: Cote) -> Option<&'static str> {
    None
}

pub fn branche(cote: Cote) -> bool {
    interfaces(false).is_ok_and(|(_, v)| v.iter().any(|a| a.cote == cote))
}

/// L'interface des LED d'un stick, ouverte.
pub struct Port {
    f: HANDLE,
    usb: WINUSB_INTERFACE_HANDLE,
}

// SAFETY: les poignées ne servent qu'au fil qui tient le Port.
unsafe impl Send for Port {}

impl Drop for Port {
    fn drop(&mut self) {
        // SAFETY: poignées valides, fermées une seule fois.
        unsafe {
            WinUsb_Free(self.usb);
            CloseHandle(self.f);
        }
    }
}

impl Port {
    pub fn ouvrir(cote: Cote) -> io::Result<Self> {
        let (l, v) = interfaces(false).map_err(io::Error::other)?;
        let a = v.iter().find(|a| a.cote == cote).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "stick non branché"))?;
        let p = if pilote(&l, a).eq_ignore_ascii_case("winusb") { acces(a) } else { None };
        let p = p.ok_or_else(|| io::Error::from(io::ErrorKind::PermissionDenied))?;
        // SAFETY: chemin terminé par zéro ; chaque poignée est vérifiée avant de servir.
        unsafe {
            let f = CreateFileW(p.as_ptr(), GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED, null_mut());
            if f == INVALID_HANDLE_VALUE {
                let e = io::Error::last_os_error();
                // Le pilote est en place : un refus veut dire qu'un autre programme tient l'interface.
                return Err(if e.kind() == io::ErrorKind::PermissionDenied { io::ErrorKind::ResourceBusy.into() } else { e });
            }
            let mut usb = zeroed();
            if WinUsb_Initialize(f, &mut usb) == 0 {
                let e = io::Error::last_os_error();
                CloseHandle(f);
                return Err(e);
            }
            for (ep, ms) in [(EP_OUT, 500u32), (EP_IN, 5)] {
                WinUsb_SetPipePolicy(usb, ep, PIPE_TRANSFER_TIMEOUT, 4, (&raw const ms).cast());
            }
            Ok(Self { f, usb })
        }
    }

    pub fn ecrire(&self, p: &[u8]) -> io::Result<()> {
        let mut n = 0;
        // SAFETY: tampon vivant pendant l'appel, bloquant car sans OVERLAPPED.
        let r = unsafe { WinUsb_WritePipe(self.usb, EP_OUT, p.as_ptr(), p.len() as u32, &mut n, null()) };
        if r == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
    }

    /// Bloqué, le stick attend qu'on lise ses erreurs ; il repart une fois ses deux canaux remis à zéro.
    pub fn debloquer(&self) {
        let mut b = [0u8; 64];
        for _ in 0..16 {
            let mut n = 0;
            // SAFETY: tampon vivant pendant l'appel, bloquant mais limité par PIPE_TRANSFER_TIMEOUT.
            if unsafe { WinUsb_ReadPipe(self.usb, EP_IN, b.as_mut_ptr(), b.len() as u32, &mut n, null()) } == 0 || n == 0 {
                break;
            }
        }
        for ep in [EP_OUT, EP_IN] {
            // SAFETY: poignée valide.
            unsafe { WinUsb_ResetPipe(self.usb, ep) };
        }
    }

    /// ERROR_BAD_COMMAND, ERROR_GEN_FAILURE, ERROR_FILE_NOT_FOUND, ERROR_DEVICE_NOT_CONNECTED
    pub fn parti(e: &io::Error) -> bool {
        matches!(e.raw_os_error(), Some(22 | 31 | 2 | 1167))
    }

    /// Le redémarrage demande des droits d'administrateur : `defaire` s'en charge.
    pub fn redemarrer(self) -> io::Result<()> {
        Ok(())
    }
}

/// Valeur brute d'un axe, entre ses bornes. Des bornes de 0 à -1 veulent dire « tous les bits à 1 ».
fn position(c: &HIDP_VALUE_CAPS, v: u32) -> f32 {
    let (min, mut max) = (c.LogicalMin as i64, c.LogicalMax as i64);
    if max <= min {
        max = (1i64 << c.BitSize.clamp(1, 32)) - 1;
    }
    let v = if min < 0 && c.BitSize < 32 && v >> (c.BitSize.max(1) - 1) & 1 == 1 { v as i64 - (1i64 << c.BitSize) } else { v as i64 };
    part(v, min, max)
}

/// Chapeau HID : huit directions dans le sens des aiguilles depuis le haut, hors bornes au repos.
fn directions(c: &HIDP_VALUE_CAPS, v: u32) -> [bool; 4] {
    let (v, nb) = (v as i64 - c.LogicalMin as i64, c.LogicalMax as i64 - c.LogicalMin as i64 + 1);
    let d = if !(0..nb).contains(&v) { None } else if nb == 4 { Some(v * 2) } else { Some(v) };
    [[7, 0, 1], [1, 2, 3], [3, 4, 5], [5, 6, 7]].map(|l| d.is_some_and(|d| l.contains(&d)))
}

/// Lit un stick jusqu'à ce qu'il parte, ou que `f` rende faux.
pub fn gestes(cote: Cote, f: &mut dyn FnMut(Geste) -> bool) -> bool {
    let Some(p) = chemin_hid(cote) else { return true };
    // SAFETY: poignées vérifiées, tampons aux tailles données par HidP_GetCaps.
    unsafe {
        let h = CreateFileW(p.as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut());
        if h == INVALID_HANDLE_VALUE {
            return true;
        }
        let mut d: PHIDP_PREPARSED_DATA = zeroed();
        let mut c: HIDP_CAPS = zeroed();
        let mut suite = true;
        if HidD_GetPreparsedData(h, &mut d) {
            if HidP_GetCaps(d, &mut c) == HIDP_STATUS_SUCCESS {
                let mut valeurs = vec![HIDP_VALUE_CAPS::default(); c.NumberInputValueCaps as usize];
                let mut nb = c.NumberInputValueCaps;
                if nb == 0 || HidP_GetValueCaps(HidP_Input, valeurs.as_mut_ptr(), &mut nb, d) != HIDP_STATUS_SUCCESS {
                    nb = 0;
                }
                valeurs.truncate(nb as usize);
                let mut b = vec![0u8; c.InputReportByteLength as usize];
                let max = HidP_MaxUsageListLength(HidP_Input, 9, d) as usize;
                let mut avant: Vec<u16> = Vec::new();
                let mut axes = [-1.0f32; AXES];
                let mut chapeau = [false; 4];
                // L'état de départ, si le joystick sait le donner ; sinon il viendra au premier geste.
                b[0] = valeurs.first().map_or(0, |v| v.ReportID);
                let mut premier = HidD_GetInputReport(h, b.as_mut_ptr().cast(), b.len() as u32);
                let mut n = b.len() as u32;
                loop {
                    if !premier && ReadFile(h, b.as_mut_ptr(), b.len() as u32, &mut n, null_mut()) == 0 {
                        break;
                    }
                    let mut l = vec![0u16; max];
                    let mut k = max as u32;
                    let deja = std::mem::take(&mut premier);
                    if HidP_GetUsages(HidP_Input, 9, 0, l.as_mut_ptr(), &mut k, d, b.as_mut_ptr(), n) != HIDP_STATUS_SUCCESS {
                        continue; // autre rapport, sans boutons
                    }
                    l.truncate(k as usize);
                    let mut g: Vec<Geste> = avant.iter().filter(|n| !l.contains(n)).map(|n| Geste::Bouton(*n, false)).collect();
                    g.extend(l.iter().filter(|n| !avant.contains(n)).map(|n| if deja { Geste::Deja(*n) } else { Geste::Bouton(*n, true) }));
                    avant = l;
                    for c in valeurs.iter().filter(|c| c.UsagePage == 1) {
                        let (de, a) = if c.IsRange { (c.Anonymous.Range.UsageMin, c.Anonymous.Range.UsageMax) } else { (c.Anonymous.NotRange.Usage, c.Anonymous.NotRange.Usage) };
                        // 0x30 à 0x37 : X, Y, Z, rotations, curseurs ; 0x39 : chapeau.
                        for u in (de.max(0x30)..=a.min(0x39)).filter(|u| *u != 0x38) {
                            let mut v = 0u32;
                            if HidP_GetUsageValue(HidP_Input, 1, c.LinkCollection, u, &mut v, d, b.as_ptr(), n) != HIDP_STATUS_SUCCESS {
                                continue;
                            }
                            if u == 0x39 {
                                let neuf = directions(c, v);
                                g.extend((0..4).filter(|i| neuf[*i] != chapeau[*i]).map(|i| Geste::Bouton(CHAPEAU + i as u16, neuf[i])));
                                chapeau = neuf;
                            } else {
                                let (i, p) = ((u - 0x30) as usize, position(c, v));
                                if std::mem::replace(&mut axes[i], p) != p {
                                    g.push(Geste::Axe(i as u8, p));
                                }
                            }
                        }
                    }
                    suite = g.into_iter().all(&mut *f);
                    if !suite {
                        break;
                    }
                }
            }
            HidD_FreePreparsedData(d);
        }
        CloseHandle(h);
        suite && f(Geste::Parti)
    }
}

fn chemin_hid(cote: Cote) -> Option<Vec<u16>> {
    // SAFETY: tailles demandées puis respectées ; le tampon est aligné sur 8 octets.
    unsafe {
        let mut g = zeroed();
        HidD_GetHidGuid(&mut g);
        let mut n = 0;
        if CM_Get_Device_Interface_List_SizeW(&mut n, &g, null(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT) != CR_SUCCESS {
            return None;
        }
        let mut b = vec![0u16; n as usize];
        if CM_Get_Device_Interface_ListW(&g, null(), b.as_mut_ptr(), n, CM_GET_DEVICE_INTERFACE_LIST_PRESENT) != CR_SUCCESS {
            return None;
        }
        let cherche = format!("vid_044f&pid_{}", cote.pid());
        b.split(|c| *c == 0).find(|p| String::from_utf16_lossy(p).to_lowercase().contains(&cherche)).map(|p| p.iter().copied().chain([0]).collect())
    }
}

pub fn dossier() -> PathBuf {
    if let Some(d) = env::var_os("STARLED_DOSSIER") {
        return d.into();
    }
    PathBuf::from(env::var_os("APPDATA").unwrap_or_default()).join("starled")
}

/// Dossiers où le jeu s'installe d'habitude, sur chaque disque.
pub fn jeux() -> Vec<PathBuf> {
    // SAFETY: appels sans mémoire partagée ; les chaînes sont terminées par zéro.
    let disques = (b'C'..=b'Z').filter(|d| unsafe { GetLogicalDrives() >> (d - b'A') & 1 == 1 && GetDriveTypeW(large(&format!("{}:\\", *d as char)).as_ptr()) == 3 });
    let mut v: Vec<PathBuf> = disques
        .flat_map(|d| ["Program Files\\", "", "Games\\", "Jeux\\"].map(|p| PathBuf::from(format!("{}:\\{p}Roberts Space Industries\\StarCitizen\\LIVE", d as char))))
        .collect();
    if v.is_empty() {
        v.push("C:\\Program Files\\Roberts Space Industries\\StarCitizen\\LIVE".into());
    }
    v
}

/// Star Citizen tourne-t-il ?
pub fn jeu_lance() -> bool {
    // SAFETY: structure à la taille annoncée, poignée fermée à la fin.
    unsafe {
        let h = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if h == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut e: PROCESSENTRY32W = zeroed();
        e.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut vu = false;
        let mut r = Process32FirstW(h, &mut e);
        while r != 0 && !vu {
            vu = etroit(&e.szExeFile).eq_ignore_ascii_case("StarCitizen.exe");
            r = Process32NextW(h, &mut e);
        }
        CloseHandle(h);
        vu
    }
}

/// Le dossier %APPDATA% est déjà réservé à l'utilisateur.
pub fn fichier_prive(p: &Path) -> io::Result<fs::File> {
    fs::OpenOptions::new().write(true).create_new(true).open(p)
}

pub fn ouvreur(url: &str) -> Command {
    let mut c = Command::new("explorer.exe");
    c.arg(url);
    c
}

/// Relance ce programme avec les droits d'administrateur (Windows demande l'accord) et l'attend.
fn eleve(arg: &str) -> Result<(), String> {
    let exe: Vec<u16> = std::os::windows::ffi::OsStrExt::encode_wide(env::current_exe().map_err(|e| e.to_string())?.as_os_str()).chain([0]).collect();
    let (verbe, arg) = (large("runas"), large(arg));
    // SAFETY: les chaînes vivent jusqu'à la fin de l'appel, la poignée est fermée une fois.
    unsafe {
        let mut s: SHELLEXECUTEINFOW = zeroed();
        s.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
        s.fMask = SEE_MASK_NOCLOSEPROCESS;
        s.lpVerb = verbe.as_ptr();
        s.lpFile = exe.as_ptr();
        s.lpParameters = arg.as_ptr();
        if ShellExecuteExW(&mut s) == 0 || s.hProcess.is_null() {
            return Err("autorisation refusée".into());
        }
        WaitForSingleObject(s.hProcess, INFINITE);
        let mut code = 1;
        GetExitCodeProcess(s.hProcess, &mut code);
        CloseHandle(s.hProcess);
        if code == 0 { Ok(()) } else { Err(format!("échec, détails dans {}", rapport().display())) }
    }
}

fn rapport() -> PathBuf {
    env::temp_dir().join("starled-pilote.log")
}

fn service_thrustmaster_actif() -> bool {
    // SAFETY: consultation seule, chaque poignée ouverte est fermée une fois.
    unsafe {
        let scm = OpenSCManagerW(null(), null(), SC_MANAGER_CONNECT);
        if scm.is_null() {
            return false;
        }
        let service = OpenServiceW(scm, large("tmHInstall").as_ptr(), SERVICE_QUERY_STATUS);
        CloseServiceHandle(scm);
        if service.is_null() {
            return false;
        }
        let mut etat = SERVICE_STATUS::default();
        let actif = QueryServiceStatus(service, &mut etat) != 0 && etat.dwCurrentState == SERVICE_RUNNING;
        CloseServiceHandle(service);
        actif
    }
}

fn bilan(c: &str, r: &Result<(), String>, mut avis: Vec<String>) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONWARNING, MB_OK};
    if matches!(c, "pilote-poser" | "autoriser") && service_thrustmaster_actif() {
        avis.push("Le service Thrustmaster Hotas (tmHInstall) est actif. Il peut remplacer WinUSB par tmhbulk et bloquer les LED. Si cela arrive, arrête tmHInstall dans services.msc puis clique sur « Autoriser » dans Starled.".into());
    }
    // Sans nouvelle installation, conserver le dernier diagnostic de redémarrage.
    if c == "autoriser" && avis.is_empty() {
        return;
    }
    let mut lignes = vec![c.to_owned()];
    if let Err(e) = r {
        lignes.push(e.clone());
    } else if avis.is_empty() {
        lignes.push("ok".into());
    }
    lignes.extend(avis.iter().map(|a| format!("Attention : {a}")));
    let _ = fs::write(rapport(), format!("{}\r\n", lignes.join("\r\n")));
    if !avis.is_empty() {
        // L'installateur ne montre pas la sortie de la commande.
        let texte = lignes[1..].join("\r\n\r\n");
        eprintln!("{texte}");
        // SAFETY: chaînes terminées par zéro, valides pendant l'appel.
        unsafe { MessageBoxW(null_mut(), large(&texte).as_ptr(), large("Starled — WinUSB").as_ptr(), MB_OK | MB_ICONWARNING) };
    }
}

/// Associe WinUSB aux LED des sticks branchés. Ne demande rien si c'est déjà fait.
pub fn autoriser() -> Result<(), String> {
    let (l, v) = interfaces(false)?;
    if v.is_empty() {
        return Err("aucun joystick SOL-R branché".into());
    }
    if v.iter().all(|a| pilote(&l, a).eq_ignore_ascii_case("winusb") && !guids(&a.id).is_empty()) {
        bilan("autoriser", &Ok(()), vec![]);
        return Ok(());
    }
    drop(l);
    eleve("pilote-poser")
}

/// Retire WinUSB et redémarre les sticks : tout redevient comme avant Starled.
pub fn defaire() -> Result<(), String> {
    let (l, v) = interfaces(true)?;
    if !v.iter().any(|a| pilote(&l, a).eq_ignore_ascii_case("winusb")) {
        return Ok(());
    }
    drop(l);
    eleve("pilote-retirer")
}

/// La partie qui tourne avec les droits d'administrateur.
pub fn commande_admin(c: &str) -> Option<Result<(), String>> {
    let mut avis = Vec::new();
    let r = match c {
        "pilote-poser" => poser(&mut avis),
        "pilote-retirer" => retirer(),
        _ => return None,
    };
    bilan(c, &r, avis);
    Some(r)
}

fn pnputil(a: &[&str]) -> bool {
    Command::new("pnputil").args(a).creation_flags(SANS_FENETRE).status().is_ok_and(|s| s.success())
}

fn poser(avis: &mut Vec<String>) -> Result<(), String> {
    // SAFETY: appel sans argument.
    if unsafe { IsUserAnAdmin() } == 0 {
        return Err("droits d'administrateur nécessaires".into());
    }
    let (l, v) = interfaces(false)?;
    super::installation::installer(&v, |a| preparer(&l, a).map_err(|e| format!("{} : {e}", a.id)), |a| {
        match Command::new("pnputil").args(["/restart-device", &a.id]).creation_flags(SANS_FENETRE).status() {
            Ok(s) if s.success() => Ok(()),
            Ok(s) => Err(format!("{} : pnputil {s}", a.id)),
            Err(e) => Err(format!("{} : pnputil {e}", a.id)),
        }
    }, avis)
}

fn preparer(l: &Liste, a: &Appareil) -> Result<(), String> {
    if !pilote(l, a).eq_ignore_ascii_case("winusb") {
        associer(l, a)?;
    }
    if guids(&a.id).is_empty() {
        // Liste de chaînes : terminée par deux zéros.
        let g: Vec<u16> = large(NOTRE_GUID).into_iter().chain([0]).collect();
        // SAFETY: données et taille en octets cohérentes.
        let r = unsafe { RegSetKeyValueW(HKEY_LOCAL_MACHINE, cle(&a.id).as_ptr(), large("DeviceInterfaceGUIDs").as_ptr(), REG_MULTI_SZ, g.as_ptr().cast(), (g.len() * 2) as u32) };
        if r != 0 {
            return Err(format!("registre : {}", io::Error::from_raw_os_error(r as i32)));
        }
    }
    Ok(())
}

/// Comme « Choisir parmi une liste de pilotes » du Gestionnaire de périphériques, dans winusb.inf seulement.
fn associer(l: &Liste, a: &Appareil) -> Result<(), String> {
    let inf = PathBuf::from(env::var_os("WINDIR").unwrap_or_else(|| OsString::from("C:\\Windows"))).join("INF\\winusb.inf");
    let mut info = a.info;
    let classe = large(CLASSE_USB);
    // SAFETY: structures à la taille annoncée ; la liste de pilotes est détruite avant de sortir.
    unsafe {
        if SetupDiSetDeviceRegistryPropertyW(l.0, &mut info, SPDRP_CLASSGUID, classe.as_ptr().cast(), (classe.len() * 2) as u32) == 0 {
            return echec("classe du périphérique");
        }
        info.ClassGuid = guid(CLASSE_USB).ok_or("classe USB")?;
        let mut p: SP_DEVINSTALL_PARAMS_W = zeroed();
        p.cbSize = size_of::<SP_DEVINSTALL_PARAMS_W>() as u32;
        if SetupDiGetDeviceInstallParamsW(l.0, &info, &mut p) == 0 {
            return echec("paramètres d'installation");
        }
        p.Flags |= DI_ENUMSINGLEINF;
        p.FlagsEx |= DI_FLAGSEX_ALLOWEXCLUDEDDRVS;
        for (d, s) in p.DriverPath.iter_mut().zip(large(&inf.to_string_lossy())) {
            *d = s;
        }
        if SetupDiSetDeviceInstallParamsW(l.0, &info, &p) == 0 {
            return echec("paramètres d'installation");
        }
        if SetupDiBuildDriverInfoList(l.0, &mut info, SPDIT_CLASSDRIVER) == 0 {
            return echec("liste des pilotes");
        }
        let r = (|| {
            let mut mieux: Option<SP_DRVINFO_DATA_V2_W> = None;
            let mut d: SP_DRVINFO_DATA_V2_W = zeroed();
            d.cbSize = size_of::<SP_DRVINFO_DATA_V2_W>() as u32;
            let mut i = 0;
            while SetupDiEnumDriverInfoW(l.0, &info, SPDIT_CLASSDRIVER, i, &mut d) != 0 {
                i += 1;
                let (nom, version) = (d.Description, d.DriverVersion);
                if etroit(&nom).to_lowercase().contains("winusb") && mieux.is_none_or(|m| version > { m.DriverVersion }) {
                    mieux = Some(d);
                }
            }
            let mut m = mieux.ok_or("WinUSB introuvable dans winusb.inf")?;
            if SetupDiSetSelectedDriverW(l.0, &mut info, &mut m) == 0 {
                return echec("choix du pilote");
            }
            let mut relancer = 0;
            if DiInstallDevice(null_mut(), l.0, &info, &m, 0, &mut relancer) == 0 {
                return echec("installation du pilote");
            }
            Ok(())
        })();
        SetupDiDestroyDriverInfoList(l.0, &info, SPDIT_CLASSDRIVER);
        r
    }
}

fn retirer() -> Result<(), String> {
    let (l, v) = interfaces(true)?;
    let ids: Vec<String> = v.iter().filter(|a| pilote(&l, a).eq_ignore_ascii_case("winusb")).map(|a| a.id.clone()).collect();
    drop(l);
    let mut ok = true;
    for id in ids {
        ok &= pnputil(&["/remove-device", &id]);
    }
    pnputil(&["/scan-devices"]);
    if ok { Ok(()) } else { Err("pilote non retiré : retire « WinUsb Device » dans le Gestionnaire de périphériques".into()) }
}

/// Pas encore de joystick virtuel sous Windows : il faudrait un pilote à part, comme vJoy.
pub fn boucle_virtuelle(_: &std::sync::Mutex<crate::virtuel::Etat>, _: tokio::sync::mpsc::UnboundedSender<(Cote, Geste)>) {}

pub async fn attendre_arret() {
    if tokio::signal::ctrl_c().await.is_err() {
        std::future::pending::<()>().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axes_et_chapeau() {
        let c = |min, max, bits| HIDP_VALUE_CAPS { LogicalMin: min, LogicalMax: max, BitSize: bits, ..Default::default() };
        assert_eq!([0, 32_768, 65_535].map(|v| position(&c(0, 65_535, 16), v)), [0.0, 0.5, 1.0]);
        assert_eq!(position(&c(0, -1, 16), 65_535), 1.0);
        assert_eq!([0x81, 0, 127].map(|v| position(&c(-127, 127, 8), v)), [0.0, 0.5, 1.0]);
        assert_eq!(directions(&c(0, 7, 4), 1), [true, true, false, false]);
        assert_eq!(directions(&c(0, 7, 4), 15), [false; 4]);
        assert_eq!(directions(&c(1, 8, 4), 7), [false, false, false, true]);
        assert_eq!(directions(&c(1, 4, 4), 3), [false, false, true, false]);
    }

    #[test]
    fn lecture_guid() {
        let g = guid(CLASSE_USB).unwrap();
        assert_eq!((g.data1, g.data2, g.data3, g.data4), (0x88BAE032, 0x5A81, 0x49F0, [0xBC, 0x3D, 0xA4, 0xFF, 0x13, 0x82, 0x16, 0xD6]));
        assert!(guid(NOTRE_GUID).is_some() && guid("{12}").is_none());
    }

    #[test]
    fn enumere_sans_stick() {
        assert!(!branche(Cote::Gauche) && chemin_hid(Cote::Droite).is_none());
        assert!(!jeux().is_empty() && !jeu_lance());
    }
}
