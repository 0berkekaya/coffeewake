import { useEffect, useState, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Activity,
  Download,
  ExternalLink,
  ShieldCheck,
  Trash2,
  TriangleAlert,
  CircleAlert,
} from "lucide-react";
import css from "./App.module.css";
type Entry = { time: number; code: number; warning: boolean };
type Timing = {
  startup: number | null;
  panel: number | null;
  settings: number | null;
};
type Summary = Timing & {
  seconds: number;
  avg: number | null;
  peak: number | null;
  starts: number;
  calls: number;
  errors: number;
  cpu: number | null;
  memory: number;
};
type Sample = Timing & {
  system: { version: string; os: string; arch: string; webview: string | null };
  cpu: number | null;
  memory: number;
  ipc: number | null;
  duration: number;
  elapsed: number | null;
  result: Summary | null;
};
const reasons: Record<number, string[]> = {
  1001: ["Motor başlatılamadı", "Engine failed to start"],
  1002: ["Bağlantı zaman aşımı", "Connection timed out"],
  1003: ["Motor bağlantısı kesildi", "Engine disconnected"],
  1004: ["Motor meşgul", "Engine busy"],
  1005: ["Yavaş yanıt", "Slow response"],
  2001: ["Uyku engellenemedi", "Could not prevent sleep"],
  3001: [
    "Ayarlar okunamadı veya kaydedilemedi",
    "Settings read or write failed",
  ],
  4001: ["Bildirim gönderilemedi", "Notification failed"],
  5001: ["Kısayol kullanılamıyor", "Shortcut unavailable"],
  6001: ["Pencere açılamadı", "Window failed to open"],
  7001: ["CLI işlemi başarısız", "CLI operation failed"],
  8001: ["Güncelleme kontrolü başarısız", "Update check failed"],
  9001: ["İşlem tamamlanamadı", "Operation failed"],
};
const call = <T,>(op: string, number?: number, text?: string) =>
  invoke<T>("diagnostics", { op, number, text });
export const logCode = (code: number) =>
  void call("record", code).catch(() => {});
const ms = (n?: number | null) => (n == null ? "—" : n + " ms");
const cpu = (n?: number | null) => (n == null ? "—" : n.toFixed(1) + "%");
export function Diagnostics({
  tr,
  active,
  failed,
  report = false,
}: {
  tr: boolean;
  active: boolean;
  failed: boolean;
  report?: boolean;
}) {
  const t = (a: string, b: string) => (tr ? a : b);
  const [sample, set] = useState<Sample>(),
    [events, rows] = useState<Entry[]>([]),
    [duration, choose] = useState(60),
    [message, tell] = useState(""),
    [busy, lock] = useState(false),
    [frozen, preview] = useState<string | null>(null),
    [note, edit] = useState(""),
    [confirm, ask] = useState(false),
    [permission, permit] = useState("unknown");
  const pending = useRef(report);
  useEffect(() => {
    pending.current = report;
  }, [report]);
  const [probe, resultProbe] = useState("");
  const failure = t(
    "Tanılama işlemi başarısız. Tekrar dene.",
    "Diagnostics failed. Try again.",
  );
  useEffect(() => {
    let alive = true,
      visible = !document.hidden,
      reading = false;
    const update = async () => {
      if (!visible || reading) return;
      reading = true;
      try {
        const data = await call<Sample>("read");

        const list = await call<Entry[]>("events").catch(() => {
          if (alive) tell(failure);
          return [];
        });
        if (alive) {
          rows(list);
          set(data);
        }
      } catch {
        if (alive) tell(failure);
      } finally {
        reading = false;
      }
    };
    const open = () => {
      visible = true;
      void update();
    };
    const hide = () => {
      visible = false;
    };
    const change = () => (document.hidden ? hide() : open());
    const timer = setInterval(update, 1000);
    void update();
    void invoke<string>("notification_status")
      .then(permit)
      .catch(() => {});
    window.addEventListener("panel-open", open);
    window.addEventListener("panel-hide", hide);
    document.addEventListener("visibilitychange", change);
    return () => {
      alive = false;
      clearInterval(timer);
      window.removeEventListener("panel-open", open);
      window.removeEventListener("panel-hide", hide);
      document.removeEventListener("visibilitychange", change);
    };
  }, [failure]);
  const live = sample?.elapsed != null;
  const engine = failed
    ? t("Erişilemiyor", "Unavailable")
    : sample?.ipc == null
      ? t("Beklemede", "Idle")
      : t("Bağlı", "Connected");
  const r = sample?.result;
  const s = sample?.system;
  const notify =
    (
      {
        ready: t("İzin verildi", "Allowed"),
        denied: t("Kapalı", "Denied"),
        quiet: t("Sessiz", "Quiet"),
        silent: t("Sessiz", "Silent"),
        undecided: t("İzin bekliyor", "Undecided"),
      } as Record<string, string>
    )[permission] ?? t("Bilinmiyor", "Unknown");
  const describe = (e: Entry) => reasons[e.code]?.[tr ? 0 : 1] ?? "—";
  const body = s
    ? [
        "Coffeewake " + s.version,
        [s.os, s.arch, s.webview ? "WebView " + s.webview : ""]
          .filter(Boolean)
          .join(" · "),
        "Engine: " +
          engine +
          " | IPC: " +
          ms(sample.ipc) +
          " | Last start: " +
          ms(sample.startup),
        "Panel: " + ms(sample.panel) + " | Settings: " + ms(sample.settings),
        "CPU: " + cpu(sample.cpu) + " | RAM: " + sample.memory + " MiB",
        r
          ? "Recording " +
            r.seconds +
            "s | " +
            r.calls +
            " calls | " +
            r.errors +
            " errors | " +
            r.starts +
            " engine connections\nIPC avg/max: " +
            ms(r.avg) +
            " / " +
            ms(r.peak) +
            " | CPU avg: " +
            cpu(r.cpu) +
            " | RAM peak: " +
            r.memory +
            " MiB\nLast start: " +
            ms(r.startup) +
            " | Panel: " +
            ms(r.panel) +
            " | Settings: " +
            ms(r.settings)
          : "",
        ...events
          .slice(0, 5)
          .map(
            (e) =>
              new Date(e.time * 1000).toISOString() +
              " CW-" +
              e.code +
              " " +
              reasons[e.code]?.[1],
          ),
      ]
        .filter(Boolean)
        .join("\n")
    : "";
  useEffect(() => {
    if (pending.current && body) {
      pending.current = false;
      preview(body);
    }
  }, [body, report]);
  async function act(op: string, n?: number, text?: string) {
    lock(true);
    tell("");
    try {
      if (op === "probe") {
        const check = await call<{ ms?: number; error?: number }>("probe");
        resultProbe(
          check.error
            ? "CW-" + check.error + " · " + reasons[check.error]?.[tr ? 0 : 1]
            : t("Motor yanıt verdi", "Engine responded") + " · " + ms(check.ms),
        );
        return;
      }
      const result = await call<string>(op, n, text);
      if (op === "export")
        tell(
          t("İndirilenler klasörüne kaydedildi · ", "Saved to Downloads · ") +
            result,
        );
      if (op === "clear") {
        ask(false);
        rows([]);
        tell(t("Kayıtlar silindi.", "Log cleared."));
      }
      if (op === "start" || op === "cancel") set(await call<Sample>("read"));
    } catch (e) {
      tell(
        String(e) === "large"
          ? t(
              "Açıklamayı kısalt veya dosyaya aktar.",
              "Shorten your description or export a file.",
            )
          : failure,
      );
    } finally {
      lock(false);
    }
  }
  const reportText = [note.trim(), frozen].filter(Boolean).join("\n\n");
  const row = (a: string, b: string) => (
    <div className={css.row}>
      <span>{a}</span>
      <b>{b}</b>
    </div>
  );
  const status = message && <p role="status">{message}</p>;
  if (frozen !== null)
    return (
      <div className={css.diag}>
        <h2>{t("Rapor önizlemesi", "Report preview")}</h2>
        <p>
          {t(
            "GitHub’da taslak açtığında aşağıdaki bilgiler GitHub’a iletilir. Gönderirsen herkes görebilir. Kişisel bilgilerini yazma.",
            "Opening a draft sends the content below to GitHub. Submitting it makes it public. Omit personal details.",
          )}
        </p>
        <textarea
          value={note}
          maxLength={500}
          onChange={(e) => edit(e.target.value)}
          aria-label={t("Açıklama", "Description")}
          placeholder={t(
            "Neler oldu? (isteğe bağlı)",
            "What happened? (optional)",
          )}
        />
        <pre>{frozen}</pre>
        <div className={css.diagActions}>
          <button
            onClick={() => {
              preview(null);
              tell("");
            }}
          >
            {t("Geri", "Back")}
          </button>
          <button
            disabled={busy}
            onClick={() => act("export", undefined, reportText)}
          >
            <Download />
            {t("Dışa aktar", "Export")}
          </button>
          <button
            className={css.primary}
            disabled={busy}
            onClick={() => act("issue", undefined, reportText)}
          >
            {t("GitHub’da taslak aç", "Open GitHub draft")}
            <ExternalLink />
          </button>
        </div>
        {status}
        <p>
          {t(
            "Dosya, önizlemeye ek olarak tüm yerel hata kodlarını ve zamanlarını içerir. GitHub taslağına yalnızca görünen kayıtlar eklenir.",
            "Files also include the full local event history. Only the entries shown here go to the GitHub draft.",
          )}
        </p>
        <button onClick={() => act("private")}>
          <ShieldCheck />
          {t(
            "Güvenlik sorununu özel bildir",
            "Report a security issue privately",
          )}
        </button>
      </div>
    );
  return (
    <div className={css.diag}>
      <div className={css.diagHead}>
        <span>
          <Activity />
          {t("Motor", "Engine")} · {sample ? engine : "…"}
        </span>
        <button disabled={busy} onClick={() => act("probe")}>
          {t("Motoru test et", "Test engine")}
        </button>
        <button
          className={css.primary}
          disabled={!body}
          onClick={() => {
            tell("");
            preview(body);
          }}
        >
          {t("Hata bildir", "Report a bug")}
        </button>
      </div>
      {probe && <p role="status">{probe}</p>}
      <div className={css.metrics}>
        {[
          [t("Motor yanıtı", "Engine response"), ms(sample?.ipc)],
          ["CPU", cpu(sample?.cpu)],
          [t("Bellek", "Memory"), sample ? sample.memory + " MiB" : "—"],
        ].map(([label, value]) => (
          <article key={label}>
            <small>{label}</small>
            <strong>{value}</strong>
          </article>
        ))}
      </div>
      <p>
        {s &&
          [s.os, s.arch, s.webview ? "WebView " + s.webview : ""]
            .filter(Boolean)
            .join(" · ")}
      </p>
      <details>
        <summary>{t("Sistem durumu", "System status")}</summary>
        {row(
          t("Uyku engelleme", "Sleep prevention"),
          failed ? "—" : active ? t("Etkin", "Active") : t("Kapalı", "Off"),
        )}
        {row(t("Bildirim izni", "Notifications"), notify)}
        {row(
          t("Son motor başlangıcı", "Last engine startup"),
          ms(sample?.startup),
        )}
        {row(
          t("Panel / Ayarlar", "Panel / Settings"),
          ms(sample?.panel) + " / " + ms(sample?.settings),
        )}
      </details>
      <h2>{t("Performans kaydı", "Performance recording")}</h2>
      <article>
        <div className={css.row}>
          {live && sample ? (
            <b>
              {sample.duration - (sample.elapsed ?? 0)}{" "}
              {t("sn kaldı", "s remaining")}
            </b>
          ) : (
            <div className={css.tabs}>
              {[30, 60, 120].map((n) => (
                <button
                  key={n}
                  aria-pressed={duration === n}
                  onClick={() => choose(n)}
                >
                  {n} {t("sn", "s")}
                </button>
              ))}
            </div>
          )}
          <button
            disabled={busy}
            onClick={() => (live ? act("cancel") : act("start", duration))}
          >
            {live ? t("İptal", "Cancel") : t("Kaydı başlat", "Start recording")}
          </button>
        </div>
        {live && sample && (
          <progress max={sample.duration} value={sample.elapsed ?? 0} />
        )}
        {r && (
          <>
            {row(
              t("Son kayıt", "Last recording"),
              r.seconds +
                " s · " +
                r.calls +
                t(" istek", " calls") +
                " · " +
                r.errors +
                t(" hata", " errors"),
            )}
            {row(
              t("Ortalama / en uzun yanıt", "Average / longest response"),
              ms(r.avg) + " / " + ms(r.peak),
            )}
            {row(
              t("Ortalama CPU / en yüksek bellek", "Average CPU / peak memory"),
              cpu(r.cpu) + " / " + r.memory + " MiB",
            )}
          </>
        )}
      </article>
      <p>
        {t(
          "Kayıt sürerken sorunu tekrarla. CPU ve bellek yalnızca masaüstü ve motor işlemlerini kapsar. Sonuç uygulama kapanana kadar saklanır.",
          "Reproduce the issue while recording. CPU and memory cover the desktop and engine processes only. Results last until you quit.",
        )}
      </p>
      <h2 className={css.split}>
        {t("Hatalar ve uyarılar", "Errors and warnings")}
        <button disabled={!events.length || busy} onClick={() => ask(!confirm)}>
          <Trash2 />
          {t("Temizle", "Clear")}
        </button>
      </h2>
      {confirm && (
        <div className={css.diagActions}>
          <button onClick={() => ask(false)}>{t("Vazgeç", "Cancel")}</button>
          <button disabled={busy} onClick={() => act("clear")}>
            {t("Tüm kayıtları sil", "Delete all events")}
          </button>
        </div>
      )}
      <article>
        {events.length ? (
          events.map((e) => (
            <div className={css.row} key={e.time + "-" + e.code}>
              <span>
                {e.warning ? (
                  <TriangleAlert color="#c98722" />
                ) : (
                  <CircleAlert color="#df564e" />
                )}{" "}
                CW-{e.code} · {describe(e)}
              </span>
              <small>
                {new Date(e.time * 1000).toLocaleString(tr ? "tr-TR" : "en-US")}
              </small>
            </div>
          ))
        ) : (
          <div className={css.row}>{t("Kayıt yok", "No events")}</div>
        )}
      </article>
      <p>
        {t(
          "Yalnızca bu cihazda · 7 gün · En fazla 5 MB. Son 30 kayıt gösterilir. Otomatik gönderim yok.",
          "Local only · 7 days · Up to 5 MB. Showing the latest 30 events. Nothing is sent automatically.",
        )}
      </p>
      <button
        disabled={busy || !body}
        onClick={() => act("export", undefined, body)}
      >
        <Download />
        {t("Rapor ve kayıtları dışa aktar", "Export report and log")}
      </button>
      {status}
    </div>
  );
}
