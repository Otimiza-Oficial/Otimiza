// O desfazer roda como administrador (o "Desfazer tudo" com o app elevado e o `--restaurar-tudo` do desinstalador, por
// `runas`) e lê o `%APPDATA%\pc-optimizer\changes.json`, um arquivo que qualquer programa da conta pode editar. Sem
// conferência, um programa sem administrador escrevia ali um registro "aplicado" (o `Debugger` do IFEO do `sethc.exe`,
// o `testsigning` do `bcdedit`, um arquivo em `System32`) e o Otimiza o gravava como administrador no próximo desfazer
// (auditoria de 30/11/2026, APP-1). Aqui cada registro do histórico é conferido contra o que o Otimiza realmente grava:
// fora da lista, é pulado e anotado no log, sem tocar no Windows.

use crate::modules::changelog::ChangeRecord;

use super::catalog::{Action, CATALOG};

/// Valores de registro que o catálogo já gravou em alguma versão publicada (tirados do histórico do `catalog.rs`): um
/// ajuste que saiu do catálogo continua no `changes.json` de quem o aplicou antes, e precisa continuar voltando.
const REGISTROS_DE_VERSOES_ANTERIORES: &[(&str, &str, &str)] = &[
    ("HKCU", r"Control Panel\Desktop", "AutoEndTasks"),
    ("HKCU", r"Control Panel\Desktop", "DragFullWindows"),
    ("HKCU", r"Control Panel\Desktop", "MenuShowDelay"),
    ("HKCU", r"Control Panel\Desktop", "UserPreferencesMask"),
    ("HKCU", r"Control Panel\Desktop\WindowMetrics", "MinAnimate"),
    (
        "HKCU",
        r"Control Panel\International\User Profile",
        "HttpAcceptLanguageOptOut",
    ),
    ("HKCU", r"Control Panel\Keyboard", "KeyboardDelay"),
    ("HKCU", r"Control Panel\Keyboard", "KeyboardSpeed"),
    ("HKCU", r"Control Panel\Mouse", "MouseSensitivity"),
    ("HKCU", r"Control Panel\Mouse", "MouseSpeed"),
    ("HKCU", r"Control Panel\Mouse", "MouseThreshold1"),
    ("HKCU", r"Control Panel\Mouse", "MouseThreshold2"),
    (
        "HKCU",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\bluetoothSync",
        "Value",
    ),
    ("HKCU", r"Software\Microsoft\GameBar", "AllowAutoGameMode"),
    ("HKCU", r"Software\Microsoft\GameBar", "AutoGameModeEnabled"),
    (
        "HKCU",
        r"Software\Microsoft\InputPersonalization",
        "RestrictImplicitInkCollection",
    ),
    (
        "HKCU",
        r"Software\Microsoft\InputPersonalization",
        "RestrictImplicitTextCollection",
    ),
    (
        "HKCU",
        r"Software\Microsoft\InputPersonalization\TrainedDataStore",
        "HarvestContacts",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Siuf\Rules",
        "NumberOfSIUFInPeriod",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Speech_OneCore\Settings\VoiceActivation\UserPreferenceForAllApps",
        "AgentActivationEnabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
        "GlobalUserDisabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
        "OemPreInstalledAppsEnabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
        "PreInstalledAppsEnabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
        "SilentInstalledAppsEnabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
        "SubscribedContent-338388Enabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
        "SubscribedContent-338389Enabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
        "TaskbarAnimations",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize",
        "StartupDelayInMSec",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects",
        "VisualFXSetting",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
        "AppCaptureEnabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\Windows.SystemToast.CapabilityAccess",
        "Enabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\Windows.SystemToast.StartupApp",
        "Enabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel",
        "Enabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\PushNotifications",
        "ToastEnabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\Search",
        "BackgroundAppGlobalToggle",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\Search",
        "BingSearchEnabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\SearchSettings",
        "IsAADCloudSearchEnabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\SearchSettings",
        "IsDynamicSearchBoxEnabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\SearchSettings",
        "IsMSACloudSearchEnabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\SmartActionPlatform\SmartClipboard",
        "Disabled",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "EnableTransparency",
    ),
    (
        "HKCU",
        r"Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement",
        "ScoobeSystemSettingEnabled",
    ),
    ("HKCU", r"Software\Microsoft\Windows\DWM", "EnableAeroPeek"),
    (
        "HKCU",
        r"Software\Microsoft\input\Settings",
        "InsightsEnabled",
    ),
    (
        "HKCU",
        r"Software\Policies\Microsoft\Windows\AppCompat",
        "DisablePCA",
    ),
    (
        "HKCU",
        r"Software\Policies\Microsoft\Windows\EdgeUI",
        "DisableMFUTracking",
    ),
    (
        "HKCU",
        r"Software\Policies\Microsoft\Windows\WindowsCopilot",
        "TurnOffWindowsCopilot",
    ),
    (
        "HKCU",
        r"System\GameConfigStore",
        "GameDVR_DXGIHonorFSEWindowsCompatible",
    ),
    (
        "HKCU",
        r"System\GameConfigStore",
        "GameDVR_EFSEFeatureFlags",
    ),
    ("HKCU", r"System\GameConfigStore", "GameDVR_Enabled"),
    ("HKCU", r"System\GameConfigStore", "GameDVR_FSEBehavior"),
    ("HKCU", r"System\GameConfigStore", "GameDVR_FSEBehaviorMode"),
    (
        "HKCU",
        r"System\GameConfigStore",
        "GameDVR_HonorUserFSEBehaviorMode",
    ),
    ("HKLM", r"SOFTWARE\Microsoft\FTH", "Enabled"),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\SQMClient\Windows",
        "CEIPEnable",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
        "NetworkThrottlingIndex",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
        "SystemResponsiveness",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
        "Affinity",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
        "Background Only",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
        "Clock Rate",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
        "GPU Priority",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
        "Priority",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
        "SFIO Priority",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
        "Scheduling Category",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Schedule\Maintenance",
        "MaintenanceDisabled",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\appDiagnostics",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\appointments",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\broadFileSystemAccess",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\chat",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\contacts",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\documentsLibrary",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\downloadsFolder",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\email",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\musicLibrary",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\phoneCall",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\phoneCallHistory",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\picturesLibrary",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\radios",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userAccountInformation",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userDataTasks",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userNotificationListener",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\videosLibrary",
        "Value",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Device Metadata",
        "PreventDeviceMetadataFromNetwork",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\DriverSearching",
        "SearchOrderConfig",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer",
        "AllowOnlineTips",
    ),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
        "EnableLUA",
    ),
    ("HKLM", r"SOFTWARE\Microsoft\Windows\Dwm", "OverlayTestMode"),
    (
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\Windows Error Reporting",
        "Disabled",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Google\Chrome",
        "BackgroundModeEnabled",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Google\Chrome",
        "StartupBoostEnabled",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\Dsh",
        "AllowNewsAndInterests",
    ),
    ("HKLM", r"SOFTWARE\Policies\Microsoft\Edge", "StartupBoost"),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\SQMClient\Windows",
        "CEIPEnable",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\WindowsStore",
        "AutoDownload",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\Windows\CurrentVersion\PushNotifications",
        "NoCloudApplicationNotification",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
        "AllowTelemetry",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization",
        "DODownloadMode",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\Windows\DriverSearching",
        "DontSearchWindowsUpdate",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\Windows\EdgeUI",
        "DisableMFUTracking",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\Windows\Explorer",
        "DisableNotificationCenter",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\Windows\Explorer",
        "DisableSearchBoxSuggestions",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\Windows\GameDVR",
        "AllowGameDVR",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\Windows\SettingSync",
        "DisableSettingSync",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\Windows\SettingSync",
        "DisableSettingSyncUserOverride",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\Windows\StorageSense",
        "AllowStorageSenseGlobal",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Microsoft\Windows\System",
        "PublishUserActivities",
    ),
    (
        "HKLM",
        r"SOFTWARE\Policies\Mozilla\Firefox",
        "BackgroundAppUpdate",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control",
        "SvcHostSplitThresholdInKB",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control",
        "WaitToKillServiceTimeout",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control\DeviceGuard",
        "EnableVirtualizationBasedSecurity",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity",
        "Enabled",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
        "HwSchMode",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling",
        "PowerThrottlingOff",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control\PriorityControl",
        "Win32PrioritySeparation",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control\Remote Assistance",
        "fAllowToGetHelp",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
        "POWERSHELL_TELEMETRY_OPTOUT",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management",
        "FeatureSettingsOverride",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management",
        "FeatureSettingsOverrideMask",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters",
        "EnablePrefetcher",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control\Session Manager\Power",
        "HiberbootEnabled",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel",
        "GlobalTimerResolutionRequests",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters",
        "EnableOplocks",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters",
        "IRPStackSize",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters",
        "SharingViolationDelay",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters",
        "SharingViolationRetries",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters",
        "Size",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters",
        "autodisconnect",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\DomainProfile",
        "EnableFirewall",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\PublicProfile",
        "EnableFirewall",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\StandardProfile",
        "EnableFirewall",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters",
        "DefaultTTL",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters",
        "MaxUserPort",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters",
        "TcpTimedWaitDelay",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\Tcpip\ServiceProvider",
        "DnsPriority",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\Tcpip\ServiceProvider",
        "HostsPriority",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\Tcpip\ServiceProvider",
        "LocalPriority",
    ),
    (
        "HKLM",
        r"SYSTEM\CurrentControlSet\Services\Tcpip\ServiceProvider",
        "NetbtPriority",
    ),
    ("HKLM", r"SYSTEM\Maps", "AutoUpdateEnabled"),
];

/// Serviços que o catálogo desliga ou já desligou em alguma versão (mesma razão da lista acima).
const SERVICOS_DO_CATALOGO: &[&str] = &[
    "AJRouter",
    "AppVClient",
    "BTAGService",
    "CertPropSvc",
    "CscService",
    "DPS",
    "DiagTrack",
    "DialogBlockingService",
    "EntAppSvc",
    "Fax",
    "FontCache",
    "FontCache3.0.0.0",
    "GraphicsPerfSvc",
    "HvHost",
    "MapsBroker",
    "Netlogon",
    "PcaSvc",
    "PhoneSvc",
    "PrintNotify",
    "QWAVE",
    "RemoteAccess",
    "RemoteRegistry",
    "RetailDemo",
    "SCPolicySvc",
    "SCardSvr",
    "SEMgrSvc",
    "ScDeviceEnum",
    "SessionEnv",
    "SharedAccess",
    "Spooler",
    "SysMain",
    "TermService",
    "WMPNetworkSvc",
    "WSearch",
    "WbioSrvc",
    "WdiServiceHost",
    "Wecsvc",
    "WerSvc",
    "WpcMonSvc",
    "XblAuthManager",
    "XblGameSave",
    "XboxNetApiSvc",
    "bthserv",
    "diagnosticshub.standardcollector.service",
    "diagsvc",
    "dmwappushservice",
    "icssvc",
    "lfsvc",
    "ssh-agent",
    "stisvc",
    "vmicguestinterface",
    "vmicheartbeat",
    "vmickvpexchange",
    "vmicrdv",
    "vmicshutdown",
    "vmictimesync",
    "vmicvmsession",
    "vmicvss",
];

const TCPIP_INTERFACES: &str = r"system\currentcontrolset\services\tcpip\parameters\interfaces\";
const CLASSE_DE_REDE: &str =
    r"system\currentcontrolset\control\class\{4d36e972-e325-11ce-bfc1-08002be10318}\";
const CLASSE_DE_VIDEO: &str =
    r"system\currentcontrolset\control\class\{4d36e968-e325-11ce-bfc1-08002be10318}\";
const ENUM_PCI: &str = r"system\currentcontrolset\enum\pci\";
const MSI: &str = r"\device parameters\interrupt management\messagesignaledinterruptproperties";
const IFEO: &str = r"software\microsoft\windows nt\currentversion\image file execution options\";
const INICIALIZACAO: &str =
    r"software\microsoft\windows\currentversion\explorer\startupapproved\run";
const PREFERENCIA_DE_PLACA: &str = r"software\microsoft\directx\usergpupreferences";

/// Os únicos elementos do `bcdedit` que o `BootLimits` devolve: os limites que `firmware::parse_boot_limits` acha e o
/// hipervisor do `DisableHypervisor`.
const BOOT_PERMITIDOS: &[&str] = &[
    "numproc",
    "truncatememory",
    "removememory",
    "hypervisorlaunchtype",
];

/// Os modos que o `sc config` recebe de volta. `boot` e `system` são de driver: o Otimiza nunca os grava.
const INICIOS_PERMITIDOS: &[&str] = &["auto", "delayed-auto", "demand", "disabled"];

/// Os arquivos de configuração que `configjogo.rs` e `configmotor.rs` reescrevem, pelo fim do caminho.
const CONFIGS_DE_JOGO: &[&str] = &[
    r"\citizenfx\gta5_settings.xml",
    r"\rockstar games\gta v\settings.xml",
    r"\fortnitegame\saved\config\windowsclient\gameusersettings.ini",
    r"\respawn\apex\local\videoconfig.txt",
    r"\730\local\cfg\cs2_video.txt",
];

fn minusculo(texto: &str) -> String {
    texto
        .trim()
        .trim_matches('\\')
        .replace('/', "\\")
        .to_lowercase()
}

/// Um pedaço só do caminho (`0001`, o GUID da interface, `jogo.exe`): sem barra, sem vazio, sem `..`.
fn um_segmento(texto: &str) -> bool {
    !texto.is_empty() && !texto.contains('\\') && texto != "." && texto != ".."
}

fn do_catalogo(hive: &str, caminho: &str, nome: &str) -> bool {
    let atuais = CATALOG
        .iter()
        .flat_map(|spec| spec.actions.iter())
        .filter_map(|acao| match acao {
            Action::Registry {
                hive, path, name, ..
            } => Some((*hive, *path, *name)),
            _ => None,
        });

    atuais
        .chain(REGISTROS_DE_VERSOES_ANTERIORES.iter().copied())
        .any(|(h, p, n)| {
            h.eq_ignore_ascii_case(hive) && minusculo(p) == caminho && n.eq_ignore_ascii_case(nome)
        })
}

/// **Pura.** O valor de registro é um dos que o Otimiza grava?
pub fn registro_permitido(hive: &str, caminho: &str, nome: &str) -> bool {
    let hive = hive.trim().to_uppercase();
    if hive != "HKLM" && hive != "HKCU" {
        return false;
    }
    let caminho = minusculo(caminho);
    let nome_min = nome.to_lowercase();

    if do_catalogo(&hive, &caminho, nome) {
        return true;
    }

    // Habilitar ou desabilitar um programa da inicialização (as duas colmeias), como o Gerenciador de Tarefas.
    if caminho == INICIALIZACAO {
        return true;
    }

    if hive == "HKCU" {
        let acessibilidade = super::acessibilidade::CHAVES
            .iter()
            .any(|(c, _)| minusculo(c) == caminho);
        return (acessibilidade && nome_min == "flags") || caminho == PREFERENCIA_DE_PLACA;
    }

    if let Some(resto) = caminho.strip_prefix(TCPIP_INTERFACES) {
        return um_segmento(resto) && (nome_min == "tcpackfrequency" || nome_min == "tcpnodelay");
    }
    if let Some(resto) = caminho.strip_prefix(CLASSE_DE_REDE) {
        return um_segmento(resto) && nome_min == "pnpcapabilities";
    }
    if let Some(resto) = caminho.strip_prefix(CLASSE_DE_VIDEO) {
        return um_segmento(resto) && nome_min == "disabledynamicpstate";
    }
    if let Some(resto) = caminho.strip_prefix(ENUM_PCI) {
        return resto.ends_with(MSI)
            && !resto.split('\\').any(|p| p == "..")
            && nome_min == "msisupported";
    }
    if let Some(resto) = caminho.strip_prefix(IFEO) {
        // Só a prioridade do jogo: o `Debugger` do IFEO abre outro programa no lugar do pedido.
        return resto.strip_suffix(r"\perfoptions").is_some_and(um_segmento)
            && nome_min == "cpupriorityclass";
    }

    false
}

/// **Pura.** O serviço volta só para um modo de início comum, e só se o catálogo mexe nele ou se não é do Windows
/// (`do_windows`, consultado à parte: o histórico não diz de onde o serviço vem).
pub fn servico_permitido(
    servico: &str,
    inicio: &str,
    do_windows: impl FnOnce(&str) -> bool,
) -> bool {
    let nome_valido = !servico.is_empty()
        && servico
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ' ' | '$' | '@'));
    if !nome_valido || !INICIOS_PERMITIDOS.contains(&inicio.trim().to_lowercase().as_str()) {
        return false;
    }
    SERVICOS_DO_CATALOGO
        .iter()
        .any(|s| s.eq_ignore_ascii_case(servico))
        || !do_windows(servico)
}

/// **Pura.** Elemento e valor do `bcdedit`: só os da lista, e o valor só com letras e números (`off`, `auto`, `4`).
pub fn boot_permitido(elemento: &str, valor: &str) -> bool {
    BOOT_PERMITIDOS.contains(&elemento.trim().to_lowercase().as_str())
        && !valor.is_empty()
        && valor.chars().all(|c| c.is_ascii_alphanumeric())
}

/// **Pura.** Só os arquivos de configuração dos jogos que o Otimiza conhece, fora da pasta do Windows.
pub fn config_de_jogo_permitida(caminho: &str, pasta_do_windows: &str) -> bool {
    let caminho = caminho.trim().replace('/', "\\").to_lowercase();
    let windows = minusculo(pasta_do_windows);
    if caminho.split('\\').any(|p| p == "..")
        || caminho.starts_with(r"\\")
        || (!windows.is_empty() && caminho.starts_with(&format!("{}\\", windows)))
    {
        return false;
    }
    let valorant = caminho.contains(r"\valorant\saved\config\")
        && caminho.ends_with(r"\windows\gameusersettings.ini");
    valorant || CONFIGS_DE_JOGO.iter().any(|fim| caminho.ends_with(fim))
}

/// O serviço é do Windows? Pelo executável no registro, com a mesma regra da tela de serviços. Sem leitura, é tratado
/// como do Windows: na dúvida, não mexe.
fn servico_do_windows(servico: &str) -> bool {
    let caminho = super::registry::read_text(
        "HKLM",
        &format!(r"SYSTEM\CurrentControlSet\Services\{}", servico),
        "ImagePath",
    )
    .ok()
    .flatten()
    .unwrap_or_default();
    let raiz = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
    let expandido = caminho
        .replace("%SystemRoot%", &raiz)
        .replace("%systemroot%", &raiz)
        .replace(r"\SystemRoot\", &format!("{}\\", raiz));
    let expandido = expandido.trim_start_matches(r"\??\");
    super::servicesaudit::e_do_sistema(expandido, &raiz)
        || expandido.to_lowercase().starts_with("system32\\")
        || super::servicesaudit::protecao(servico, servico).is_some()
}

/// `Err` com o motivo quando o registro do histórico não é algo que o Otimiza grava: o desfazer pula e anota.
pub fn conferir(registro: &ChangeRecord) -> Result<(), String> {
    let recusa = || {
        Err(format!(
            "pulado: \"{}\" não é algo que o Otimiza grava (o histórico pode ter sido alterado por outro programa)",
            registro.describe()
        ))
    };
    let ok = match registro {
        ChangeRecord::RegistryValue {
            hive, path, name, ..
        } => registro_permitido(hive, path, name),
        ChangeRecord::ServiceStartType { service, previous } => {
            servico_permitido(service, previous, servico_do_windows)
        }
        ChangeRecord::BootLimits { removed } => removed.iter().all(|(k, v)| boot_permitido(k, v)),
        ChangeRecord::GameConfig { caminho, .. } => config_de_jogo_permitida(
            caminho,
            &std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string()),
        ),
        // Os outros já conferem por conta própria (`pacote`, tarefas fora da Microsoft, drivers pela API do fabricante)
        // ou só mexem em energia e na tela.
        _ => true,
    };
    if ok {
        Ok(())
    } else {
        recusa()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modules::changelog::PreviousValue;

    fn reg(hive: &str, path: &str, name: &str) -> ChangeRecord {
        ChangeRecord::RegistryValue {
            hive: hive.into(),
            path: path.into(),
            name: name.into(),
            previous: PreviousValue::Text(r"C:\Users\x\a.exe".into()),
        }
    }

    /// Os ataques da auditoria (APP-1): nenhum passa.
    #[test]
    fn o_historico_alterado_nao_vira_escrita_de_administrador() {
        let ifeo = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options";
        assert!(conferir(&reg("HKLM", &format!(r"{ifeo}\sethc.exe"), "Debugger")).is_err());
        assert!(conferir(&reg(
            "HKLM",
            &format!(r"{ifeo}\sethc.exe\PerfOptions"),
            "Debugger"
        ))
        .is_err());
        assert!(conferir(&reg(
            "HKLM",
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
            "x"
        ))
        .is_err());
        assert!(conferir(&reg(
            "HKCU",
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            "x"
        ))
        .is_err());
        assert!(conferir(&reg(
            "HKLM",
            r"SYSTEM\CurrentControlSet\Services\WinDefend",
            "Start"
        ))
        .is_err());
        assert!(conferir(&reg("HKU", r"S-1-5-18\Software", "x")).is_err());
        assert!(conferir(&ChangeRecord::BootLimits {
            removed: vec![("testsigning".into(), "on".into())]
        })
        .is_err());
        assert!(conferir(&ChangeRecord::BootLimits {
            removed: vec![("nointegritychecks".into(), "on".into())]
        })
        .is_err());
        assert!(!boot_permitido(
            "numproc",
            "4 /set {current} testsigning on"
        ));
        for caminho in [
            r"C:\Windows\System32\drivers\etc\hosts",
            r"C:\Windows\System32\CitizenFX\gta5_settings.xml",
            r"C:\Users\x\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Startup\a.bat",
            r"C:\Users\x\CitizenFX\..\..\a.exe",
        ] {
            assert!(
                !config_de_jogo_permitida(caminho, r"C:\Windows"),
                "{caminho}"
            );
        }
        assert!(!servico_permitido("WinDefend", "disabled", |_| true));
        assert!(!servico_permitido("MeuServico", "boot", |_| false));
        assert!(!servico_permitido("x\" & calc", "auto", |_| false));
    }

    /// O que o Otimiza grava de verdade continua voltando.
    #[test]
    fn o_que_o_otimiza_grava_continua_voltando() {
        for spec in CATALOG {
            for acao in spec.actions {
                if let Action::Registry {
                    hive, path, name, ..
                } = acao
                {
                    assert!(
                        registro_permitido(hive, path, name),
                        "{} {hive}\\{path}\\{name}",
                        spec.id
                    );
                }
            }
        }
        for (h, p, n) in REGISTROS_DE_VERSOES_ANTERIORES {
            assert!(registro_permitido(h, p, n));
        }
        let interfaces = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{0A1B2C3D-0000-1111-2222-333344445555}";
        assert!(registro_permitido("HKLM", interfaces, "TcpAckFrequency"));
        assert!(registro_permitido("HKLM", interfaces, "TCPNoDelay"));
        assert!(registro_permitido(
            "HKLM",
            r"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}\0001",
            "PnPCapabilities"
        ));
        assert!(registro_permitido(
            "HKLM",
            r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0000",
            "DisableDynamicPstate"
        ));
        assert!(registro_permitido(
            "HKLM",
            r"SYSTEM\CurrentControlSet\Enum\PCI\VEN_10DE&DEV_1F82\4&abc&0&0008\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties",
            "MSISupported"
        ));
        assert!(registro_permitido(
            "HKLM",
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\FiveM.exe\PerfOptions",
            "CpuPriorityClass"
        ));
        assert!(registro_permitido(
            "HKCU",
            r"SOFTWARE\Microsoft\DirectX\UserGpuPreferences",
            r"C:\Jogos\jogo.exe"
        ));
        assert!(registro_permitido(
            "HKCU",
            r"Control Panel\Accessibility\StickyKeys",
            "Flags"
        ));
        assert!(registro_permitido(
            "HKLM",
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            "Discord"
        ));

        for spec in CATALOG {
            for acao in spec.actions {
                if let Action::DisableService { name } = acao {
                    assert!(servico_permitido(name, "demand", |_| true), "{name}");
                }
            }
        }
        assert!(servico_permitido("MeuServicoDeTerceiro", "auto", |_| false));
        assert!(boot_permitido("hypervisorlaunchtype", "auto"));
        assert!(boot_permitido("numproc", "4"));

        for caminho in [
            r"C:\Users\x\AppData\Roaming\CitizenFX\gta5_settings.xml",
            r"C:\Users\x\Documents\Rockstar Games\GTA V\settings.xml",
            r"C:\Users\x\AppData\Local\FortniteGame\Saved\Config\WindowsClient\GameUserSettings.ini",
            r"C:\Users\x\Saved Games\Respawn\Apex\local\videoconfig.txt",
            r"C:\Program Files (x86)\Steam\userdata\123\730\local\cfg\cs2_video.txt",
            r"C:\Users\x\AppData\Local\VALORANT\Saved\Config\abc-br\Windows\GameUserSettings.ini",
        ] {
            assert!(
                config_de_jogo_permitida(caminho, r"C:\Windows"),
                "{caminho}"
            );
        }
    }

    /// O desfazer passa por aqui antes de cada registro: sem a chamada, a lista não protege nada.
    #[test]
    fn o_desfazer_confere_antes_de_gravar() {
        let fonte = include_str!("mod.rs");
        let corpo = fonte
            .split("fn revert_changes(")
            .nth(1)
            .expect("revert_changes existe");
        let conferencia = corpo
            .find("desfazer_seguro::conferir")
            .expect("o desfazer chama a conferência");
        let primeira_escrita = corpo
            .find("registry::restore")
            .expect("o desfazer grava registro");
        assert!(
            conferencia < primeira_escrita,
            "a conferência precisa vir antes da primeira escrita"
        );
    }
}
