import { transparencyLevel } from "./transparency";
import { Diagnostics, logCode } from "./Diagnostics";
import { diagnosticCode, errorMessage } from "./errors";
import React, { useState, useEffect, useRef } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import {
  Settings,
  Keyboard,
  Monitor,
  SlidersHorizontal,
  Info,
  Activity,
  Power,
  X,
  Plus,
  ChevronRight,
  Bell,
  BatteryCharging,
  Battery,
  BatteryWarning,
  Sun,
  Moon,
  Zap,
  AppWindow,
  Terminal,
  RefreshCw,
  ShieldCheck,
  ChevronDown,
} from "lucide-react";
import css from "./App.module.css";
import { ReleaseSettings, DependencyLicenses } from "./ReleaseSettings";
import { CliSettings } from "./CliSettings";
import license from "../../../LICENSE?raw";
import appIcon from "../src-tauri/icons/128x128.png";
type Prefs = {
  ac_only: boolean;
  stop_unplugged: boolean;
  max_minutes: number;
  tray_visible: boolean;
  check_updates: boolean;
  notifications: boolean;
  notification_sound: boolean;
  notices: boolean[];
  confirm_exit: boolean;
  click_toggle: boolean;
  tray_time: boolean;
  paused: string[];
  delay: number;
  default_minutes: number;
  shortcuts: string[];
  automatic: boolean;
  apps: string[];
  protect: boolean;
  threshold: number;
  transparency: number;
  sync_transparency: boolean;
  language: string;
  theme: string;
  font_family?: string;
  presets: number[];
  display: boolean;
};
type Status = {
  limit_remaining?: number | null;
  timer_limited?: boolean;
  waiting?: number | null;
  battery: { percent: number; on_battery: boolean } | null;
  warning: number | null;
  extra: number | null;
  active: boolean;
  manual: boolean;
  remaining: number | null;
  remaining_ms?: number | null;
  sampled?: number;
  rule_pids?: [number, number][];
  watched: number[];
  prefs: Prefs;
};
const isSettings = location.hash === "#settings";
const brand = (
  <div className={css.brand}>
    <img src={appIcon} width="25" height="25" alt="" />
    Coffeewake
  </div>
);
function Switch({
  value,
  title,
  change,
  disabled = false,
}: {
  disabled?: boolean;
  value: boolean;
  title: string;
  change: () => void;
}) {
  return (
    <button
      className={css.switch}
      disabled={disabled}
      aria-label={title}
      role="switch"
      aria-checked={value}
      onClick={change}
    />
  );
}
function format(n: number) {
  return [Math.floor(n / 3600), Math.floor(n / 60) % 60, n % 60]
    .map((x) => String(x).padStart(2, "0"))
    .join(":");
}
function Countdown({ state }: { state: Status }) {
  const [now, tick] = useState(() => performance.now());
  const end =
    (state.sampled ?? now) +
    (state.remaining_ms ?? (state.remaining ?? 0) * 1000);
  const left = Math.max(0, end - Math.max(now, state.sampled ?? 0));
  useEffect(() => {
    if (!left) return;
    const timer = setTimeout(
      () => tick(performance.now()),
      Math.max(1, left % 1000 || 1000),
    );
    return () => clearTimeout(timer);
  }, [end, now]);
  return <>{format(Math.ceil(left / 1000))}</>;
}
const filename = (path: string) => path.split(/[\\/]/).pop() || path;
const FontOptions = React.memo(({ fonts }: { fonts: string[] | null }) => (
  <>
    {fonts?.map((name) => (
      <option key={name} value={name}>
        {name}
      </option>
    ))}
  </>
));
function App() {
  const queue = useRef<Promise<unknown>>(Promise.resolve());
  const snapshot = useRef("");
  const polling = useRef(false);
  const [fonts, setFonts] = useState<string[] | null>(null);
  const [fontPreview, previewFont] = useState<string | null>(null);
  useEffect(() => {
    if (!isSettings) return;
    let loadedAt = -Infinity;
    let loading = false;
    const read = () => {
      if (loading || performance.now() - loadedAt < 60_000) return;
      loading = true;
      void invoke<string[]>("installed_fonts")
        .then((names) => {
          loadedAt = performance.now();
          setFonts(Array.isArray(names) ? names : []);
        })
        .catch(() => setFonts([]))
        .finally(() => {
          loading = false;
        });
    };
    if (!document.hidden) read();
    window.addEventListener("focus", read);
    window.addEventListener("panel-open", read);
    return () => {
      window.removeEventListener("focus", read);
      window.removeEventListener("panel-open", read);
    };
  }, []);
  const [applications, list] = useState<[string, number][]>([]);
  const [dontAsk, skip] = useState(false);
  const [selection, setSelection] = useState("always");
  const [noticeResult, noticeFeedback] = useState("");
  const [selected, choose] = useState("");
  const [recording, record] = useState(-1);
  const [registered, keys] = useState<boolean[]>([]);
  const pending = useRef(0);
  const [themePreview, previewTheme] = useState("");

  const [state, set] = useState<Status>(),
    [actionError, error] = useState(""),
    [statusError, setStatusError] = useState(""),
    [page, go] = useState(0),
    [report, setReport] = useState(false),
    [minutes, edit] = useState(""),
    [pid, setPid] = useState(""),
    [closing, confirmExit] = useState(false);
  const err = actionError || statusError;
  const issue = () => {
    if (isSettings) {
      setReport(true);
      go(7);
    } else void invoke("settings", { tab: 7 });
  };
  useEffect(() => {
    if (err) logCode(diagnosticCode(err));
  }, [err]);
  const [preview, setPreview] = useState<number | null>(null);
  const [threshold, setThreshold] = useState<number | null>(null);
  const [systemTr, setSystemTr] = useState(navigator.language.startsWith("tr"));
  const [launch, setLaunch] = useState<boolean | null>(null);
  const [working, workingOn] = useState(false);
  useEffect(() => {
    void invoke<boolean>("system_language")
      .then((v) => {
        if (typeof v === "boolean") setSystemTr(v);
      })
      .catch(() => {});
    if (!isSettings) return;
    const refreshStartup = () =>
      void invoke<boolean>("startup", { enabled: null })
        .then(setLaunch)
        .catch(() => setLaunch(null));
    refreshStartup();
    window.addEventListener("panel-open", refreshStartup);
    return () => window.removeEventListener("panel-open", refreshStartup);
  }, []);
  const isMac = navigator.platform.startsWith("Mac");
  const [permission, setPermission] = useState("");
  const [sending, setSending] = useState(false);
  useEffect(() => {
    if (!isSettings || !isMac || page !== 3) return;
    let alive = true;
    const read = () =>
      void invoke<string>("notification_status")
        .then((v) => {
          if (alive) setPermission(v);
        })
        .catch(() => {
          if (alive) setPermission("unknown");
        });
    read();
    window.addEventListener("focus", read);
    window.addEventListener("panel-open", read);
    return () => {
      alive = false;
      window.removeEventListener("focus", read);
      window.removeEventListener("panel-open", read);
    };
  }, [page, isMac]);
  const [dark, setDark] = useState(
    () => matchMedia("(prefers-color-scheme: dark)").matches,
  );
  useEffect(() => {
    const media = matchMedia("(prefers-color-scheme: dark)");
    const sync = () => setDark(media.matches);
    media.addEventListener("change", sync);
    return () => media.removeEventListener("change", sync);
  }, []);
  const [reduced, setReduced] = useState(
    () => matchMedia("(prefers-reduced-transparency: reduce)").matches,
  );
  useEffect(() => {
    const query = matchMedia("(prefers-reduced-transparency: reduce)");
    const sync = () => setReduced(query.matches);
    query.addEventListener("change", sync);
    return () => query.removeEventListener("change", sync);
  }, []);
  const [access, setAccess] = useState<number | null>(null);
  const followSystem = state?.prefs.sync_transparency ?? false;
  const sequence = useRef(0),
    debounce = useRef<number | undefined>(undefined);
  useEffect(() => {
    if (recording < 0) return;
    void invoke("recording", { enabled: true });
    const conflict = () => error("conflict");
    const cancel = () => record(-1);
    window.addEventListener("shortcut-conflict", conflict);
    window.addEventListener("blur", cancel);
    return () => {
      void invoke("recording", { enabled: false });
      window.removeEventListener("shortcut-conflict", conflict);
      window.removeEventListener("blur", cancel);
    };
  }, [recording]);
  const theme = themePreview || state?.prefs.theme;
  useEffect(() => {
    if (!theme) return;
    let alive = true;
    const sync = () =>
      void invoke<number>("accessibility", { theme })
        .then((flags) => {
          if (alive) setAccess(Number(flags) || 0);
        })
        .catch(() => {
          if (alive) setAccess(4);
        });
    sync();
    window.addEventListener("panel-open", sync);
    window.addEventListener("focus", sync);
    const timer = followSystem
      ? window.setInterval(() => {
          if (!document.hidden) sync();
        }, 2000)
      : undefined;
    return () => {
      alive = false;
      clearInterval(timer);
      window.removeEventListener("panel-open", sync);
      window.removeEventListener("focus", sync);
    };
  }, [theme, followSystem]);
  const loadApps = () =>
    invoke<[string, number][]>("applications")
      .then(list)
      .catch((e) => error(String(e)));
  useEffect(() => {
    if (!isSettings) return;
    if (page === 2) void loadApps();
    if (page === 5)
      void invoke<boolean[]>("registered")
        .then(keys)
        .catch((e) => error(String(e)));
  }, [page]);
  const cancelCustom = React.useCallback(() => {
    clearTimeout(debounce.current);
    debounce.current = undefined;
    edit("");
  }, []);
  useEffect(() => {
    if (isSettings) return;
    const hidden = () => {
      if (document.hidden) cancelCustom();
    };
    const events = ["panel-hide", "quit-request", "blur", "pagehide"];
    events.forEach((event) => window.addEventListener(event, cancelCustom));
    document.addEventListener("visibilitychange", hidden);
    return () => {
      clearTimeout(debounce.current);
      events.forEach((event) =>
        window.removeEventListener(event, cancelCustom),
      );
      document.removeEventListener("visibilitychange", hidden);
    };
  }, [cancelCustom]);

  function send(action = "status", data: object = {}) {
    if (action !== "status") pending.current++;
    const id = ++sequence.current;
    const call = () => invoke<Status>("engine", { cmd: { action, ...data } });
    const operation =
      action === "status" ? call() : queue.current.then(call, call);
    if (action !== "status") queue.current = operation;
    return operation
      .then((result) => {
        if (id === sequence.current) {
          const sig = JSON.stringify(
            isSettings
              ? { ...result, remaining_ms: null, remaining: null }
              : result,
          );
          if (sig !== snapshot.current || action !== "status") {
            snapshot.current = sig;
            set({ ...result, sampled: performance.now() });
          }
          setStatusError("");
          if (action !== "status") error("");
        }
        return result;
      })
      .catch((e) => {
        if (id !== sequence.current) return;
        if (action === "status") setStatusError(String(e));
        else error(String(e));
      })
      .finally(() => {
        if (action !== "status") pending.current--;
      });
  }
  useEffect(() => {
    const poll = () => {
      if (!document.hidden && !pending.current && !polling.current) {
        polling.current = true;
        void send().finally(() => {
          polling.current = false;
        });
      }
    };
    // Some WebView2 windows remain visible to the DOM after native hide.
    let timer: number | undefined;
    const resume = () => {
      if (timer === undefined) timer = window.setInterval(poll, 1000);
      poll();
    };
    const suspend = () => {
      clearInterval(timer);
      timer = undefined;
    };
    const visibility = () => (document.hidden ? suspend() : resume());
    visibility();
    document.addEventListener("visibilitychange", visibility);
    window.addEventListener("panel-hide", suspend);
    const exit = () =>
      send().then((s) => {
        if (s?.active && s.prefs.confirm_exit === false)
          void send("stopAll").then((ok) => ok && invoke("quit"));
        else if (s?.active) {
          skip(false);
          confirmExit(true);
        } else if (s) void invoke("quit");
      });
    window.addEventListener("custom-time", () => {
      confirmExit(false);
      setTimeout(() => {
        const input = document.querySelector<HTMLInputElement>(
          "input[inputmode=numeric]",
        );
        input?.focus();
        input?.select();
      }, 100);
    });
    window.addEventListener("tracking", () => {
      go(2);
      void loadApps();
    });
    window.addEventListener("general", () => go(0));
    window.addEventListener("diagnose", issue);
    const onError = (event: Event) =>
      error((event as CustomEvent<string>).detail);
    window.addEventListener("engine-error", onError);
    window.addEventListener("quit-request", exit);
    const refresh = () => {
      if (timer !== undefined) poll();
    };
    window.addEventListener("focus", resume);
    window.addEventListener("refresh", refresh);
    const open = () => {
      resume();
      requestAnimationFrame(() =>
        requestAnimationFrame(() => void invoke("painted").catch(() => {})),
      );
      if (
        !isMac &&
        !document.querySelector('[data-still="true"]') &&
        !matchMedia("(prefers-reduced-motion: reduce)").matches
      ) {
        document.querySelector("." + css.app)?.animate(
          [
            {
              opacity: 0.45,
              transform: isSettings ? "translateY(4px)" : "translateY(-4px)",
            },
            { opacity: 1, transform: "none" },
          ],
          { duration: 190, easing: "cubic-bezier(.2,.75,.3,1)" },
        );
      }
    };
    window.addEventListener("panel-open", open);
    return () => {
      suspend();
      document.removeEventListener("visibilitychange", visibility);
      window.removeEventListener("panel-hide", suspend);
      window.removeEventListener("panel-open", open);
      window.removeEventListener("focus", resume);
      window.removeEventListener("refresh", refresh);
      window.removeEventListener("engine-error", onError);
      window.removeEventListener("diagnose", issue);
      window.removeEventListener("quit-request", exit);
    };
  }, []);
  const language = state?.prefs.language ?? "system";
  const tr = language === "tr" || (language === "system" && systemTr);
  useEffect(() => {
    document.documentElement.lang = tr ? "tr" : "en";
  }, [tr]);
  if (!state && page === 7)
    return (
      <div className={css.app} data-panel="false">
        <div className={css.settings} style={{ gridTemplateColumns: "1fr" }}>
          <section>
            <button onClick={() => go(0)}>{tr ? "Geri" : "Back"}</button>
            <Diagnostics active={false} failed tr={tr} report={report} />
          </section>
        </div>
      </div>
    );
  if (!state)
    return (
      <div className={css.wait}>
        {err.startsWith("Invalid settings.json:") ? (
          <>
            <p>
              {systemTr
                ? "Ayarlar okunamadı. Bozuk dosyayı yedekleyip varsayılan ayarlarla devam edebilirsin."
                : "Settings are damaged. Back up the file and continue with defaults."}
            </p>
            <button
              onClick={() =>
                void invoke("recover_settings")
                  .then(() => send())
                  .catch((e) => error(String(e)))
              }
            >
              {systemTr ? "Yedekle ve sıfırla" : "Back up and reset"}
            </button>
          </>
        ) : err ? (
          errorMessage(err, systemTr)
        ) : (
          "Coffeewake…"
        )}
        {err && (
          <>
            <button onClick={issue}>
              CW-{diagnosticCode(err)} ·{" "}
              {systemTr ? "Hata bildir" : "Report bug"}
            </button>
            <button onClick={() => void invoke("quit")}>
              {systemTr ? "Çıkış" : "Quit"}
            </button>
          </>
        )}
      </div>
    );
  const { prefs, active, remaining, watched } = state;
  const rules = prefs.apps ?? [];
  const chosen = applications.find(([, pid]) => String(pid) === selected);
  const automatic = prefs.automatic ?? true;

  const t = (trText: string, en: string) => (tr ? trText : en);
  const save = (data: Partial<Prefs>) => send("patch", { changes: data });
  const family = fontPreview ?? prefs.font_family ?? "";
  const chooseFont = (value: string) => {
    previewFont(value);
    void save({ font_family: value }).finally(() =>
      previewFont((old) => (old === value ? null : old)),
    );
  };
  const fontLabel = t("Yazı tipi", "Font");
  const systemLabel = t("Sistem (varsayılan)", "System (default)");
  const restricted = prefs.ac_only && state.battery?.on_battery;
  const launchLabel = t("Oturum açıldığında başlat", "Launch at login");
  const powerRequired = t(
    "Başlatmak için şarja bağla",
    "Connect power to start",
  );
  const paused = prefs.paused ?? [];
  const enabled = prefs.notifications ?? true;
  const sound = prefs.notification_sound ?? true;
  const permissions: Record<string, string> = {
    ready: t("İzin verildi", "Allowed"),
    denied: t("İzin kapalı", "Denied"),
    quiet: t("Banner kapalı", "Banners off"),
    silent: t("Sistem sesi kapalı", "Notification sounds off"),
    undecided: t("Henüz istenmedi", "Not requested yet"),
    unknown: t("Okunamadı", "Unavailable"),
  };
  const testNotification = async () => {
    setSending(true);
    noticeFeedback("");
    try {
      const result = await invoke<string>("test_notice", { tr, sound });
      if (result === "denied") error("notification");
      if (isMac) setPermission(result);
      noticeFeedback(
        result === "denied"
          ? t(
              "Sistem Ayarları → Bildirimler → Coffeewake üzerinden izin ver.",
              "Allow Coffeewake in System Settings → Notifications.",
            )
          : result === "quiet"
            ? t(
                "Gönderildi. macOS’ta banner kapalı.",
                "Sent. Banners are disabled in macOS.",
              )
            : result === "undecided"
              ? t("Bildirim izni bekleniyor.", "Awaiting permission.")
              : result === "silent" && sound
                ? t(
                    "Gönderildi. macOS’ta bildirim sesi kapalı.",
                    "Sent. Notification sounds are disabled in macOS.",
                  )
                : isMac
                  ? t(
                      "macOS bildirimi kabul etti.",
                      "macOS accepted the notification.",
                    )
                  : t("İstek gönderildi.", "Request sent."),
      );
    } catch {
      error("notification");
      noticeFeedback(
        t(
          "Gönderim doğrulanamadı. Tekrar dene.",
          "Could not confirm delivery. Try again.",
        ),
      );
    } finally {
      setSending(false);
    }
  };
  const notices = prefs.notices ?? [
    false,
    true,
    false,
    false,
    true,
    true,
    true,
  ];
  const labels = tr
    ? [
        "Coffeewake etkinleştirildi",
        "Zamanlayıcı tamamlandı",
        "Son 5 dakika",
        "İşlem takibi başladı",
        "Tüm işlemler tamamlandı",
        "Düşük pil nedeniyle durduruldu",
        "Yeni güncelleme mevcut",
      ]
    : [
        "Coffeewake enabled",
        "Timer finished",
        "Five minutes left",
        "Process tracking started",
        "All processes finished",
        "Stopped on low battery",
        "Update available",
      ];
  const start = (m: number) => {
    cancelCustom();
    void send("start", { seconds: m * 60 });
  };
  const display = isSettings
    ? t("Uyanık tutarken ekranı da açık tut", "Keep the display on while awake")
    : t("Ekranı açık tut", "Keep display awake");
  const displaySwitch = (
    <Switch
      title={display}
      value={prefs.display}
      change={() => send("display", { enabled: !prefs.display })}
    />
  );
  const glassAvailable = access !== null && !(access & 4);
  const transparent = transparencyLevel(
    preview ?? prefs.transparency,
    followSystem,
    reduced || !!((access ?? 0) & 1),
    glassAvailable,
  );
  const followLabel = t("Sistemi takip et", "Follow system");
  const levelLabel = t("Saydamlık düzeyi", "Transparency level");
  const powerLabel = t("Düşük pilde durdur", "Stop on low battery");
  const protection = (
    <Switch
      title={powerLabel}
      value={prefs.protect}
      change={() => save({ protect: !prefs.protect })}
    />
  );
  const source = state.battery
    ? state.battery.on_battery
      ? t("Pilde", "On battery")
      : t("Prizde", "Plugged in")
    : "";
  const range = (
    key: "transparency" | "threshold",
    value: number | null,
    setValue: (n: number | null) => void,
    title: string,
    disabled = false,
  ) => {
    const limit = key === "threshold";
    const commit = (el: HTMLInputElement) => {
      if (el.disabled) return;
      const n = Number(el.value);
      if (n !== prefs[key]) void save({ [key]: n }).then(() => setValue(null));
      else setValue(null);
    };
    return (
      <label className={css.range}>
        <input
          type="range"
          disabled={disabled}
          min={limit ? 5 : 0}
          max={limit ? 90 : 100}
          value={value ?? prefs[key]}
          aria-label={title}
          onChange={(e) => setValue(Number(e.target.value))}
          onPointerUp={(e) => commit(e.currentTarget)}
          onKeyUp={(e) => commit(e.currentTarget)}
          onBlur={(e) => {
            if (value !== null) commit(e.currentTarget);
          }}
        />
        <output>{value ?? prefs[key]}%</output>
      </label>
    );
  };
  const pages = [
    t("Genel", "General"),
    t("Güç ve Pil", "Power & battery"),
    t("Otomatik Mod", "Auto mode"),
    t("Bildirimler", "Notifications"),
    t("Hakkında", "About"),
    t("Kısayollar", "Shortcuts"),
    "CLI",
    t("Tanılama", "Diagnostics"),
  ];
  const icons = [
    SlidersHorizontal,
    BatteryCharging,
    Zap,
    Bell,
    Info,
    Keyboard,
    Terminal,
    Activity,
  ];
  const row = (label: React.ReactNode, control: React.ReactNode) => (
    <div className={css.row}>
      <span>{label}</span>
      {control}
    </div>
  );
  const toggle = (
    label: string,
    key:
      | "ac_only"
      | "check_updates"
      | "tray_visible"
      | "automatic"
      | "notifications"
      | "notification_sound"
      | "confirm_exit"
      | "tray_time",
    value: boolean,
  ) =>
    row(
      label,
      <Switch
        title={label}
        value={value}
        change={() => save({ [key]: !value })}
      />,
    );
  const noticeRow = (index: number) => (
    <React.Fragment key={index}>
      {row(
        labels[index],
        <Switch
          title={labels[index]}
          disabled={!enabled}
          value={notices[index]}
          change={() =>
            save({ notices: notices.map((v, i) => (index === i ? !v : v)) })
          }
        />,
      )}
    </React.Fragment>
  );
  const mode = theme === "system" ? (dark ? "dark" : "light") : theme;
  const settings = (tab: number) => {
    cancelCustom();
    return invoke("settings", { tab });
  };
  const watchedLabel =
    watched.length +
    t(
      " aktif işlem",
      watched.length === 1 ? " active process" : " active processes",
    );
  const alert = err && page !== 7 && (
    <div role="alert" className={css.error + " " + css.problem}>
      <span>
        <b>CW-{diagnosticCode(err)}</b> · {errorMessage(err, tr)}
      </span>
      <button onClick={issue}>{t("Hata bildir", "Report bug")}</button>
      <button
        aria-label={t("Kapat", "Close")}
        onClick={() => {
          error("");
          setStatusError("");
        }}
      >
        <X />
      </button>
    </div>
  );
  const bind = async (index: number, value: string) => {
    record(-1);
    pending.current++;
    ++sequence.current;
    try {
      const status = await invoke<Status>("bind", { index, value });
      snapshot.current = "";
      set({ ...status, sampled: performance.now() });
      keys(await invoke<boolean[]>("registered"));
      error("");
    } catch (e) {
      error(String(e));
    } finally {
      pending.current--;
    }
  };
  return (
    <div
      className={css.app}
      data-mode={mode}
      data-panel={!isSettings}
      data-mac={isMac}
      data-glass={glassAvailable}
      data-still={!!((access ?? 0) & 2)}
      style={
        {
          fontFamily: family
            ? JSON.stringify(family) + ", system-ui, sans-serif"
            : undefined,
          "--surface": 100 - transparent + "%",
          "--tint": 100 - transparent * 0.8 + "%",
          "--card": 100 - transparent * 0.55 + "%",
        } as React.CSSProperties
      }
    >
      {isSettings ? (
        <div className={css.settings}>
          <nav aria-label={t("Ayar bölümleri", "Settings sections")}>
            {brand}
            {[0, 1, 2, 3, 5, 6, 7, 4].map((i) => {
              const a = pages[i];
              const Icon = icons[i];
              return (
                <button
                  key={i}
                  aria-pressed={page === i}
                  onClick={() => {
                    setReport(false);
                    go(i);
                  }}
                >
                  <span className={css.tile}>
                    <Icon />
                  </span>
                  {a}
                </button>
              );
            })}
          </nav>
          <section key={page} aria-label={pages[page]} tabIndex={0}>
            <h1>{pages[page]}</h1>
            {alert}
            {page === 0 && (
              <>
                <h2>{t("Görünüm", "Appearance")}</h2>
                <article>
                  {row(
                    t("Tema", "Theme"),
                    <div className={css.tabs}>
                      {["system", "light", "dark"].map((key, i) => (
                        <button
                          key={key}
                          aria-pressed={key === theme}
                          onClick={() => {
                            previewTheme(key);
                            void save({ theme: key }).finally(() =>
                              previewTheme((old) => (old === key ? "" : old)),
                            );
                          }}
                        >
                          {i === 0 ? <Monitor /> : i === 1 ? <Sun /> : <Moon />}
                          {tr
                            ? ["Sistem", "Açık", "Koyu"][i]
                            : ["System", "Light", "Dark"][i]}
                        </button>
                      ))}
                    </div>,
                  )}
                  {row(
                    t("Dil", "Language"),
                    <select
                      aria-label={t("Dil", "Language")}
                      value={prefs.language}
                      onChange={(e) => save({ language: e.target.value })}
                    >
                      <option value="system">{t("Sistem", "System")}</option>
                      <option value="tr">Türkçe</option>
                      <option value="en">English</option>
                    </select>,
                  )}
                  <div className={css.fontPicker}>
                    <div>
                      <label htmlFor="fontFamily">{fontLabel}</label>
                      <div className={css.fontExample}>
                        <strong>{t("Uyku serbest", "Sleep allowed")}</strong>
                        <small>
                          {t("Normal uyku ayarları", "Default sleep settings")}{" "}
                          · 01:25:30
                        </small>
                      </div>
                    </div>
                    <div className={css.fontOptions}>
                      <select
                        id="fontFamily"
                        value={family}
                        onChange={(e) => chooseFont(e.target.value)}
                      >
                        <option value="">{systemLabel}</option>
                        {family && !fonts?.includes(family) && (
                          <option value={family}>
                            {family}
                            {fonts ? t(" (bulunamadı)", " (missing)") : ""}
                          </option>
                        )}
                        <FontOptions fonts={fonts} />
                      </select>
                      {family && (
                        <button onClick={() => chooseFont("")}>
                          {t("Sisteme dön", "Use system font")}
                        </button>
                      )}
                      {fonts?.length === 0 && (
                        <small>
                          {t(
                            "Yazı tipleri yüklenemedi.",
                            "Could not load fonts.",
                          )}
                        </small>
                      )}
                    </div>
                  </div>
                </article>
                <h2>{t("Saydamlık", "Transparency")}</h2>
                <article>
                  {row(
                    followLabel,
                    <Switch
                      title={followLabel}
                      value={followSystem}
                      disabled={!glassAvailable}
                      change={() => {
                        setPreview(null);
                        void save({ sync_transparency: !followSystem });
                      }}
                    />,
                  )}
                  {!followSystem &&
                    row(
                      levelLabel,
                      range(
                        "transparency",
                        preview,
                        setPreview,
                        levelLabel,
                        !glassAvailable,
                      ),
                    )}
                </article>
                {access !== null && !glassAvailable ? (
                  <p>
                    {t(
                      "Bu cihazda cam efekti kullanılamıyor.",
                      "Glass effects are unavailable on this device.",
                    )}
                  </p>
                ) : (
                  followSystem && (
                    <p>
                      {t(
                        "Sistem efektleri açıkken %50 saydamlık kullanılır. Kapalıyken arka plan opaktır.",
                        "Transparency is 50% when system effects are on. Otherwise, the background is opaque.",
                      )}
                    </p>
                  )
                )}
                <h2>
                  {t("Başlangıç ve hızlı kontrol", "Startup & quick controls")}
                </h2>
                <article>
                  {row(
                    launchLabel,
                    launch === null ? (
                      <small>{t("Durum alınamadı", "Unavailable")}</small>
                    ) : (
                      <Switch
                        title={launchLabel}
                        value={launch}
                        disabled={working}
                        change={async () => {
                          workingOn(true);
                          try {
                            setLaunch(
                              await invoke<boolean>("startup", {
                                enabled: !launch,
                              }),
                            );
                            error("");
                          } catch {
                            error("startup");
                          } finally {
                            workingOn(false);
                          }
                        }}
                      />
                    ),
                  )}
                  {toggle(
                    isMac
                      ? t("Menü çubuğunda göster", "Show in menu bar")
                      : t("Sistem tepsisinde göster", "Show in system tray"),
                    "tray_visible",
                    prefs.tray_visible !== false,
                  )}
                  {prefs.tray_visible === false && (
                    <p>
                      {t(
                        "Panele dönmek için Coffeewake’i yeniden aç veya panel kısayolunu kullan.",
                        "Reopen Coffeewake or use the panel shortcut to get back.",
                      )}
                    </p>
                  )}
                  {prefs.tray_visible !== false &&
                    row(
                      t("Sol tıklama", "Left click"),
                      <select
                        aria-label={t("Sol tıklama", "Left click")}
                        value={prefs.click_toggle ? "toggle" : "panel"}
                        onChange={(e) =>
                          save({ click_toggle: e.target.value === "toggle" })
                        }
                      >
                        <option value="panel">
                          {t("Paneli göster", "Show panel")}
                        </option>
                        <option value="toggle">
                          {t("Aç / kapat", "Toggle")}
                        </option>
                      </select>,
                    )}
                  {isMac &&
                    prefs.tray_visible !== false &&
                    toggle(
                      t("Menü çubuğunda kalan süre", "Time left in menu bar"),
                      "tray_time",
                      !!prefs.tray_time,
                    )}
                  {toggle(
                    t(
                      "Aktif oturumda çıkış onayı",
                      "Confirm exit during sessions",
                    ),
                    "confirm_exit",
                    prefs.confirm_exit !== false,
                  )}
                </article>
                <h2>{t("Güncellemeler", "Updates")}</h2>
                <article>
                  {toggle(
                    t(
                      "Güncellemeleri otomatik kontrol et",
                      "Automatically check for updates",
                    ),
                    "check_updates",
                    prefs.check_updates !== false,
                  )}
                </article>
                <p>
                  {t(
                    "Günde bir kez GitHub’dan son kararlı sürüm sorgulanır. Otomatik indirme yapılmaz.",
                    "Checks GitHub daily for the latest stable release. No automatic downloads.",
                  )}
                </p>
                <h2>{t("Zamanlayıcı", "Timer")}</h2>
                <article>
                  {row(
                    t("Varsayılan süre", "Default duration"),
                    <select
                      aria-label={t("Varsayılan süre", "Default duration")}
                      value={prefs.default_minutes || 0}
                      onChange={(e) =>
                        save({ default_minutes: +e.target.value })
                      }
                    >
                      <option value={0}>{t("Süresiz", "Indefinite")}</option>
                      {Array.from(
                        new Set([
                          ...prefs.presets,
                          ...(prefs.default_minutes
                            ? [prefs.default_minutes]
                            : []),
                        ]),
                      ).map((m) => (
                        <option key={m} value={m}>
                          {m + t(" dk", " min")}
                        </option>
                      ))}
                    </select>,
                  )}
                  {row(
                    t("Hızlı süreler (dk)", "Time presets (min)"),
                    <div className={css.tabs}>
                      {prefs.presets.map((v, i) => (
                        <input
                          key={i + "-" + v}
                          type="number"
                          aria-label={t("Süre ", "Time ") + (i + 1)}
                          required
                          min={1}
                          max={9999}
                          defaultValue={v}
                          onKeyDown={(e) => {
                            if (e.key === "Enter") e.currentTarget.blur();
                          }}
                          onBlur={(e) => {
                            let field = e.target;
                            if (!field.validity.valid) {
                              field.value = String(v);
                              return;
                            }
                            const presets = [...prefs.presets];
                            presets[i] = Number(field.value);
                            if (presets[i] !== v) void save({ presets });
                          }}
                        />
                      ))}
                    </div>,
                  )}
                </article>
              </>
            )}
            {page === 1 && (
              <>
                <h2>{t("Ekran ve süre", "Display & duration")}</h2>
                <article>
                  {row(display, displaySwitch)}
                  {row(
                    t("Maksimum uyanık kalma süresi", "Maximum awake time"),
                    <select
                      aria-label={t("Maksimum süre", "Maximum duration")}
                      value={prefs.max_minutes ?? 0}
                      onChange={(e) => save({ max_minutes: +e.target.value })}
                    >
                      {[0, 60, 120, 240, 480, 720, 1440].map((n) => (
                        <option key={n} value={n}>
                          {n
                            ? n / 60 + t(" sa", " h")
                            : t("Sınırsız", "Unlimited")}
                        </option>
                      ))}
                    </select>,
                  )}
                  {state.limit_remaining != null &&
                    row(
                      t("Sınıra kalan süre", "Time to limit"),
                      <b>{format(state.limit_remaining)}</b>,
                    )}
                </article>
                <p>
                  {t(
                    "Sınır manuel, otomatik ve CLI oturumlarının kesintisiz toplam süresine uygulanır.",
                    "The limit covers continuous use across manual, automatic and CLI sessions.",
                  )}
                </p>
                <h2>{t("Güç kaynağı", "Power source")}</h2>
                <article>
                  {state.battery
                    ? row(
                        <>
                          <BatteryCharging />
                          {source}
                        </>,
                        <div className={css.level}>
                          <meter
                            min="0"
                            max="100"
                            value={state.battery.percent}
                          />
                          {state.battery.percent}%
                        </div>,
                      )
                    : row(t("Pil", "Battery"), "—")}
                  {toggle(
                    t(
                      "Yalnızca şarja bağlıyken çalış",
                      "Run only when plugged in",
                    ),
                    "ac_only",
                    !!prefs.ac_only,
                  )}
                  {row(
                    t("Şarjdan çıkarıldığında durdur", "Stop when unplugged"),
                    <Switch
                      title={t(
                        "Şarjdan çıkarıldığında durdur",
                        "Stop when unplugged",
                      )}
                      disabled={prefs.ac_only}
                      value={!!(prefs.ac_only || prefs.stop_unplugged)}
                      change={() =>
                        save({ stop_unplugged: !prefs.stop_unplugged })
                      }
                    />,
                  )}
                </article>
                <h2>{t("Pil koruması", "Battery protection")}</h2>
                <article>
                  {row(powerLabel, protection)}
                  {prefs.protect &&
                    row(
                      t("Pil eşiği", "Battery threshold"),
                      range(
                        "threshold",
                        threshold,
                        setThreshold,
                        t("Pil eşiği", "Battery threshold"),
                      ),
                    )}
                </article>
                {prefs.protect && (
                  <p>
                    {t(
                      "Pilde çalışırken eşikte 60 saniyelik bir uyarı açılır. 10 dakika ekleyebilir veya hemen durdurabilirsin. Yanıt vermezsen yalnızca Coffeewake oturumları durur.",
                      "On battery, the threshold triggers a 60-second warning. Add 10 minutes or stop immediately. Without a reply, only Coffeewake sessions stop.",
                    )}
                  </p>
                )}
                {!state.battery && (
                  <p>
                    {t("Pil bilgisi alınamıyor.", "Battery data unavailable.")}
                  </p>
                )}
              </>
            )}
            {page === 5 && (
              <>
                {" "}
                <h2>
                  {t("Global klavye kısayolları", "Global keyboard shortcuts")}
                </h2>
                <p>
                  {t(
                    "Bir kısayolu seçip yeni tuşlara bas. Esc ile vazgeçebilirsin.",
                    "Select a shortcut and press a new combination. Esc cancels.",
                  )}
                </p>
                <article>
                  {[
                    t("Coffeewake aç / kapat", "Toggle Coffeewake"),
                    t("Paneli göster", "Show panel"),
                    t(
                      "Ekranı açık tut (oturum sırasında)",
                      "Keep display on (during a session)",
                    ),
                    t("Sayaç başlat", "Start timer") +
                      " · " +
                      prefs.presets[0] +
                      t(" dk", " min"),
                  ].map((label, i) => {
                    const key = prefs.shortcuts?.[i] || "";
                    const shown = isMac
                      ? key
                          .replace("Alt", "⌥")
                          .replace("Shift", "⇧")
                          .replace("Ctrl", "⌃")
                          .replace("Super", "⌘")
                          .split("+")
                          .join(" ")
                      : key.split("+").join(" + ");
                    return (
                      <React.Fragment key={label}>
                        {row(
                          label,
                          <div className={css.controls}>
                            {key && registered[i] === false && (
                              <small>{t("Çakışma", "Conflict")}</small>
                            )}
                            <button
                              className={css.capture}
                              aria-pressed={recording === i}
                              onClick={(e) => {
                                e.currentTarget.focus();
                                record(i);
                              }}
                              onBlur={() => record(-1)}
                              onKeyDown={(e) => {
                                if (recording !== i || e.key === "Tab") return;
                                e.preventDefault();
                                if (e.key === "Escape") {
                                  record(-1);
                                  return;
                                }
                                if (
                                  e.repeat ||
                                  ["Control", "Meta", "Alt", "Shift"].includes(
                                    e.key,
                                  )
                                )
                                  return;
                                const mods = [
                                  e.ctrlKey && "Ctrl",
                                  e.altKey && "Alt",
                                  e.shiftKey && "Shift",
                                  e.metaKey && "Super",
                                ].filter(Boolean);
                                if (
                                  !(e.ctrlKey || e.altKey || e.metaKey) ||
                                  !/^(Key[A-Z]|Digit[0-9]|F([1-9]|1[0-2]))$/.test(
                                    e.code,
                                  )
                                ) {
                                  error("modifier");
                                  return;
                                }
                                void bind(
                                  i,
                                  [
                                    ...mods,
                                    e.code.replace(/^(Key|Digit)/, ""),
                                  ].join("+"),
                                );
                              }}
                            >
                              {recording === i
                                ? t("Tuşlara bas…", "Press keys…")
                                : shown || t("Ata", "Assign")}
                            </button>
                            {key && (
                              <button
                                aria-label={label + t(" kaldır", " clear")}
                                onClick={() => bind(i, "")}
                              >
                                <X />
                              </button>
                            )}
                          </div>,
                        )}
                      </React.Fragment>
                    );
                  })}
                </article>
                <p>
                  {t(
                    "Zamanlayıcı ilk hızlı süreyi kullanır. Süreyi Genel bölümünden değiştirebilirsin.",
                    "The timer uses the first preset. Change it in General.",
                  )}
                </p>
              </>
            )}
            {page === 2 && (
              <>
                <h2>{t("Görev takibi", "Task tracking")}</h2>
                <article>
                  {toggle(
                    t(
                      "Kalıcı uygulama takibini etkinleştir",
                      "Enable persistent app tracking",
                    ),
                    "automatic",
                    automatic,
                  )}
                  {row(
                    t("Son işlemden sonra bekle", "Wait after last process"),
                    <select
                      aria-label={t("Bekleme süresi", "Wait time")}
                      value={prefs.delay ?? 0}
                      onChange={(e) => save({ delay: +e.target.value })}
                    >
                      {Array.from(
                        new Set([0, 30, 60, 300, 600, 900, prefs.delay ?? 0]),
                      )
                        .sort((a, b) => a - b)
                        .map((n) => (
                          <option key={n} value={n}>
                            {n === 0
                              ? t("Bekleme yok", "No delay")
                              : n % 60 !== 0
                                ? n + t(" sn", " sec")
                                : n / 60 + t(" dk", " min")}
                          </option>
                        ))}
                    </select>,
                  )}
                </article>
                <h2 className={css.split}>
                  {t("Uygulamalar ve işlemler", "Apps & processes")}
                  <small>{watchedLabel}</small>
                </h2>
                <article>
                  {rules.map((path, index) => {
                    const on = !paused.includes(path);
                    const ids = state.rule_pids
                      ? state.rule_pids
                          .filter(([rule]) => rule === index)
                          .map(([, pid]) => pid)
                      : applications
                          .filter(
                            ([p, id]) => p === path && watched.includes(id),
                          )
                          .map(([, id]) => id);
                    return (
                      <div className={css.task} key={path}>
                        <AppWindow />
                        <div title={path}>
                          {filename(path)}
                          <small>
                            {!automatic || !on
                              ? t("Duraklatıldı", "Paused")
                              : ids.length
                                ? "PID " + ids.join(", ")
                                : t("Her açıldığında", "On every launch")}
                          </small>
                        </div>
                        <Switch
                          title={filename(path)}
                          disabled={!automatic}
                          value={on}
                          change={() =>
                            send("rule", { op: on ? "pause" : "resume", path })
                          }
                        />
                        <button
                          aria-label={
                            t("Kaldır", "Remove") + " " + filename(path)
                          }
                          onClick={() => send("rule", { op: "remove", path })}
                        >
                          <X />
                        </button>
                      </div>
                    );
                  })}
                  {watched
                    .filter((id) =>
                      state.rule_pids
                        ? !state.rule_pids.some(([, pid]) => pid === id)
                        : !applications.some(
                            ([p, n]) =>
                              n === id &&
                              rules.includes(p) &&
                              automatic &&
                              !paused.includes(p),
                          ),
                    )
                    .map((id) => {
                      const path = applications.find(([, n]) => n === id)?.[0];
                      return (
                        <div className={css.task} key={id}>
                          <Terminal />
                          <div>
                            {path ? filename(path) : "PID " + id}
                            <small>
                              {t("Tek seferlik", "Once")}
                              {path ? " · PID " + id : ""}
                            </small>
                          </div>
                          <button
                            aria-label={t("Takibi bırak", "Unwatch") + " " + id}
                            onClick={() => send("unwatch", { pid: id })}
                          >
                            <X />
                          </button>
                        </div>
                      );
                    })}
                  {!rules.length && !watched.length && (
                    <div className={css.task}>
                      <AppWindow />
                      <div>
                        {t(
                          "Henüz takip edilen uygulama yok",
                          "No apps tracked yet",
                        )}
                        <small>
                          {t(
                            "Çalışan bir uygulama seç veya işlem kimliği gir.",
                            "Choose a running app or enter a process ID.",
                          )}
                        </small>
                      </div>
                    </div>
                  )}
                  <form
                    className={css.add}
                    onSubmit={async (e) => {
                      e.preventDefault();
                      if (selection !== "pid" && !chosen) return;
                      const ok =
                        selection === "always" && chosen
                          ? await send("rule", { op: "add", path: chosen[0] })
                          : await send("watch", {
                              pid: selection === "pid" ? +pid : chosen?.[1],
                            });
                      if (ok) {
                        setPid("");
                        choose("");
                        void loadApps();
                      }
                    }}
                  >
                    {selection === "pid" ? (
                      <input
                        aria-label="PID"
                        type="number"
                        min="1"
                        max="4294967295"
                        placeholder={t("İşlem kimliği (PID)", "Process ID")}
                        value={pid}
                        required
                        onChange={(e) => setPid(e.target.value)}
                      />
                    ) : (
                      <>
                        <select
                          required
                          aria-label={t("Uygulama", "Application")}
                          value={selected}
                          onChange={(e) => choose(e.target.value)}
                        >
                          <option value="">
                            {t(
                              "Çalışan uygulama seç…",
                              "Choose a running app…",
                            )}
                          </option>
                          {applications.map(([path, id]) => (
                            <option value={id} key={id} title={path}>
                              {filename(path)} · {id}
                            </option>
                          ))}
                        </select>
                        <button
                          type="button"
                          title={t("Yenile", "Refresh")}
                          aria-label={t("Yenile", "Refresh")}
                          onClick={() => loadApps()}
                        >
                          <RefreshCw />
                        </button>
                      </>
                    )}
                    <select
                      aria-label={t("Takip türü", "Tracking type")}
                      value={selection}
                      onChange={(e) => setSelection(e.target.value)}
                    >
                      <option value="always">{t("Kalıcı", "Always")}</option>
                      <option value="once">{t("Bir kez", "Once")}</option>
                      <option value="pid">PID</option>
                    </select>
                    <button
                      disabled={
                        selection === "pid"
                          ? !pid
                          : !chosen ||
                            (selection === "always" &&
                              rules.includes(chosen[0]))
                      }
                    >
                      <Plus />
                      {t("Ekle", "Add")}
                    </button>
                  </form>
                </article>
                <p>
                  {state.waiting
                    ? t("Bekleme süresi · ", "Waiting · ") +
                      format(state.waiting)
                    : !automatic
                      ? t(
                          "Kalıcı kurallar duraklatıldı. Tek seferlik takip devam eder.",
                          "Saved rules are paused. One-time watches continue.",
                        )
                      : t(
                          "Kalıcı uygulamalar her açıldığında takip edilir. Tek seferlik takip işlem kapanınca biter. Manuel zamanlayıcı bağımsız çalışır.",
                          "Saved apps are tracked each time they open. One-time watches end on exit. Manual timers run independently.",
                        )}
                </p>
              </>
            )}
            {page === 3 && (
              <>
                <h2>{t("Bildirim izni", "Notification preference")}</h2>
                <article>
                  {toggle(
                    t("Bildirimlere izin ver", "Allow notifications"),
                    "notifications",
                    enabled,
                  )}
                  {isMac &&
                    row(
                      t("macOS bildirim izni", "macOS permission"),
                      <small>{permissions[permission] ?? "…"}</small>,
                    )}
                  {isMac &&
                    enabled &&
                    toggle(
                      t("Bildirim sesi", "Notification sound"),
                      "notification_sound",
                      sound,
                    )}
                </article>
                <h2>{t("Oturum ve zamanlayıcı", "Session & timer")}</h2>
                <article>{[0, 1, 2].map(noticeRow)}</article>
                <h2>
                  {t("İşlem takibi ve pil", "Process tracking & battery")}
                </h2>
                <article>{[3, 4, 5].map(noticeRow)}</article>
                <div className={css.testNotice}>
                  <button
                    disabled={!enabled || sending}
                    onClick={testNotification}
                  >
                    <Bell />
                    {t("Test bildirimi gönder", "Send test notification")}
                  </button>
                  <small role="status">{noticeResult}</small>
                </div>
                {prefs.check_updates !== false && (
                  <>
                    <h2>{t("Güncellemeler", "Updates")}</h2>
                    <article>{noticeRow(6)}</article>
                  </>
                )}
              </>
            )}
            {page === 7 && (
              <Diagnostics
                tr={tr}
                active={active}
                failed={!!statusError}
                report={report}
              />
            )}
            {page === 6 && <CliSettings tr={tr} issue={issue} />}
            {page === 4 && (
              <>
                <div className={css.identity}>
                  <img src={appIcon} width={58} height={58} alt="" />
                  <div>
                    Coffeewake
                    <small>{isMac ? "macOS" : "Windows"}</small>
                  </div>
                </div>
                <p>
                  {t(
                    "Coffeewake, belirlediğin süre boyunca veya seçtiğin uygulamalar çalışırken bilgisayarının uykuya geçmesini önler. Bu sırada ekranı da açık tutabilirsin.",
                    "Coffeewake keeps your computer awake for a set time or while your selected apps are running. You can also keep the display on during that time.",
                  )}
                </p>
                <ReleaseSettings tr={tr} issue={issue} />
                <h2>{t("Gizlilik ve lisanslar", "Privacy & licenses")}</h2>
                <article>
                  {row(
                    <>
                      <ShieldCheck />
                      {t(
                        "Telemetri ve kullanım analizi",
                        "Telemetry & analytics",
                      )}
                    </>,
                    t("Yok", "None"),
                  )}
                  {row(
                    t("Depolama", "Storage"),
                    t("Bu cihazda", "On this device"),
                  )}
                  <details>
                    <summary>
                      {t("Açık kaynak lisansı", "Open-source license")}
                      <span>
                        MIT <ChevronDown />
                      </span>
                    </summary>
                    <p>{license}</p>
                  </details>
                  <DependencyLicenses tr={tr} />
                </article>
              </>
            )}
          </section>
        </div>
      ) : (
        <div className={css.pop} data-watched={!!watched.length}>
          <div className={css.head} data-tauri-drag-region>
            {brand}
            <button
              aria-label={t("Ayarlar", "Settings")}
              onClick={() => settings(0)}
            >
              <Settings />
            </button>
            <button
              aria-label={t("Gizle", "Hide")}
              onClick={() => {
                cancelCustom();
                void invoke("hide");
              }}
            >
              <X />
            </button>
          </div>
          <div className={css.banner} data-on={active}>
            <div className={css.mainControl}>
              <div>
                <strong>
                  {active
                    ? t("Sistem uyanık", "System awake")
                    : t("Uyku serbest", "Sleep allowed")}
                </strong>
                <small>
                  {restricted ? (
                    powerRequired
                  ) : state.timer_limited && remaining !== null ? (
                    <>
                      <Countdown state={state} />
                      {t(" · Süre sınırı", " · Session limit")}
                    </>
                  ) : state.extra != null ? (
                    t("Pil ek süresi · ", "Battery extension · ") +
                    format(state.extra)
                  ) : state.limit_remaining != null &&
                    (remaining === null ||
                      state.limit_remaining < remaining) ? (
                    format(state.limit_remaining) +
                    t(" sınıra kaldı", " to limit")
                  ) : remaining !== null ? (
                    <>
                      <Countdown state={state} />
                      {t(" kaldı", " left")}
                    </>
                  ) : state.manual ? (
                    t("Sen kapatana kadar", "Until turned off")
                  ) : state.waiting ? (
                    format(state.waiting) + t(" bekleme", " delay")
                  ) : active ? (
                    watchedLabel
                  ) : (
                    t("Normal uyku ayarları", "Default sleep settings")
                  )}
                </small>
              </div>
              <Switch
                disabled={!!restricted}
                title="Coffeewake"
                value={active}
                change={() => {
                  cancelCustom();
                  void send("toggle");
                }}
              />
            </div>
            <div className={css.displayOption} aria-hidden={!active}>
              {active &&
                row(
                  <>
                    <Monitor />
                    {display}
                  </>,
                  displaySwitch,
                )}
            </div>
          </div>
          <div className={css.times}>
            {prefs.presets.map((m, i) => (
              <button disabled={!!restricted} key={i} onClick={() => start(m)}>
                {m % 60 === 0 ? m / 60 + t(" sa", " h") : m + t(" dk", " min")}
              </button>
            ))}
            <input
              disabled={!!restricted}
              inputMode="numeric"
              aria-label={t("Özel süre", "Custom time")}
              placeholder={t("dk", "min")}
              value={minutes}
              onChange={(e) => {
                clearTimeout(debounce.current);
                let v = e.target.value;
                if (!/^\d{0,4}$/.test(v)) return;
                edit(v);
                if (+v > 0)
                  debounce.current = window.setTimeout(() => {
                    if (document.hidden) cancelCustom();
                    else start(+v);
                  }, 650);
              }}
              onKeyDown={(e) => {
                if (e.key === "Escape") cancelCustom();
                if (e.key === "Enter" && +minutes > 0) start(+minutes);
              }}
            />
          </div>
          {row(
            <>
              <Battery />
              {powerLabel}
            </>,
            protection,
          )}
          {!!watched.length && (
            <button className={css.link} onClick={() => settings(2)}>
              <Activity />
              {watched.length
                ? watchedLabel
                : t("İşlem takibi", "Process tracking")}
              <ChevronRight />
            </button>
          )}
          {state.warning != null && !closing && (
            <div className={css.overlay} role="alert">
              <BatteryWarning />
              <h2>
                {t("Düşük pil", "Low battery")} · {state.battery?.percent}%
              </h2>
              <p>
                {t(
                  "Coffeewake " +
                    state.warning +
                    " saniye içinde uykuya izin verecek.",
                  "Coffeewake will allow sleep in " +
                    state.warning +
                    (state.warning === 1 ? " second." : " seconds."),
                )}
              </p>
              <button onClick={() => send("stopAll")}>
                {t("Durdur", "Stop")}
              </button>
              <button
                className={css.primary}
                onClick={() => send("batteryExtra")}
              >
                {t("+10 dakika", "+10 minutes")}
              </button>
            </div>
          )}
          {alert}
          {closing && (
            <div className={css.overlay}>
              <Power />
              <p>
                {t(
                  "Tüm Coffeewake oturumlarını durdurup çıkılsın mı?",
                  "Stop all Coffeewake sessions and quit?",
                )}
              </p>
              <label className={css.remember}>
                <input
                  type="checkbox"
                  checked={dontAsk}
                  onChange={(e) => skip(e.target.checked)}
                />
                {t("Tekrar sorma", "Don’t ask again")}
              </label>
              <button onClick={() => confirmExit(false)}>
                {t("Vazgeç", "Cancel")}
              </button>
              <button
                className={css.primary}
                onClick={() =>
                  (dontAsk
                    ? save({ confirm_exit: false })
                    : Promise.resolve(true)
                  ).then(
                    (saved) =>
                      saved &&
                      send("stopAll").then((ok) => ok && invoke("quit")),
                  )
                }
              >
                {t("Durdur ve çık", "Stop and quit")}
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
