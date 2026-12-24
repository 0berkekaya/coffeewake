import { logCode } from "./Diagnostics";
import { errorMessage } from "./errors";
import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  RefreshCw,
  Download,
  Terminal,
  CheckCircle2,
  AlertTriangle,
} from "lucide-react";
import css from "./App.module.css";
type CommandStatus =
  "update" | "ready" | "installed" | "missing" | "conflict" | "unavailable";
type Report = {
  dir: string;
  configured: boolean;
  target: string | null;
  commands: { name: string; path: string; state: CommandStatus }[];
};
export function CliSettings({ tr, issue }: { tr: boolean; issue: () => void }) {
  const t = (a: string, b: string) => (tr ? a : b);
  const [report, setReport] = useState<Report>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  async function check(operation: "status" | "install" | "update" | "path") {
    setBusy(true);
    setError("");
    try {
      setReport(await invoke<Report>("cli_setup", { operation }));
    } catch (e) {
      logCode(7001);
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  useEffect(() => {
    void check("status");
  }, []);
  const labels: Record<CommandStatus, string> = {
    update: t("Güncelleme hazır", "Update available"),
    ready: t("PATH’te hazır", "On PATH"),
    installed: report?.configured
      ? t("PATH ayarlandı", "PATH configured")
      : t("Yüklü", "Installed"),
    missing: t("Yüklü değil", "Not installed"),
    conflict: t("Ad kullanımda", "Name in use"),
    unavailable: t("Pakette yok", "Not bundled"),
  };
  const has = (state: CommandStatus) =>
    report?.commands.some((cmd) => cmd.state === state);
  const example = report?.commands.find(
    (cmd) => cmd.state === "ready" || cmd.state === "installed",
  )?.name;
  const installable = report?.commands
    .filter((cmd) => cmd.state === "missing")
    .map((cmd) => cmd.name)
    .join(", ");
  return (
    <div className={css.cli}>
      <h2 className={css.split}>
        {t("Komut satırı araçları", "Command-line tools")}
        <button disabled={busy} onClick={() => check("status")}>
          <RefreshCw />
          {t("Yeniden kontrol et", "Check again")}
        </button>
      </h2>
      {error && (
        <p role="alert">
          CW-7001 · {errorMessage(error, tr)}{" "}
          <button onClick={issue}>{t("Hata bildir", "Report bug")}</button>
        </p>
      )}
      {!report && busy && <p>{t("Kontrol ediliyor…", "Checking…")}</p>}
      {report && (
        <>
          <article aria-live="polite">
            {report.commands.map((cmd) => (
              <div key={cmd.name} className={css.task}>
                <Terminal />
                <div>
                  <code>{cmd.name}</code>
                  <small>{cmd.path}</small>
                </div>
                <span data-status={cmd.state}>
                  {cmd.state === "conflict" ? (
                    <AlertTriangle />
                  ) : cmd.state === "ready" || cmd.state === "installed" ? (
                    <CheckCircle2 />
                  ) : null}
                  {labels[cmd.state]}
                </span>
              </div>
            ))}
          </article>
          {has("update") && (
            <button
              className={css.primary}
              disabled={busy}
              onClick={() => check("update")}
            >
              <Download />
              {t("CLI araçlarını güncelle", "Update CLI tools")}
            </button>
          )}
          {has("conflict") && (
            <p>
              {t(
                "Kullanımdaki dosyalara dokunulmaz. Kaynağı doğrulanamayan sürümler de korunur.",
                "Existing files are left untouched. This includes unrecognized versions.",
              )}
            </p>
          )}
          {installable && (
            <>
              <h2>{t("Kullanıcı hesabına yükle", "Install for this user")}</h2>
              <article>
                <div className={css.row}>
                  <span>
                    <code>{installable}</code>
                  </span>
                  <button
                    className={css.primary}
                    disabled={busy}
                    onClick={() => check("install")}
                  >
                    <Download />
                    {t("Yükle", "Install")}
                  </button>
                </div>
              </article>
              <p>
                {t(
                  "Araçlar bu uygulamayla birlikte gelir. Kurulum PATH’i değiştirmez ve yönetici izni gerektirmez.",
                  "Tools are bundled with this app. Installation leaves PATH unchanged and needs no administrator access.",
                )}
              </p>
            </>
          )}
          {has("installed") && (
            <>
              <h2>{t("Terminal erişimi", "Terminal access")}</h2>
              {report.configured ? (
                <p>
                  {t(
                    "PATH ayarı kaydedildi. Yeni bir terminal açıp aşağıdaki komutu dene.",
                    "PATH saved. Open a new terminal and try the command below.",
                  )}
                </p>
              ) : report.target ? (
                <article>
                  <div className={css.task}>
                    <div>
                      {t(
                        "Kullanıcı PATH’inin sonuna ekle",
                        "Append to user PATH",
                      )}
                      <small>{report.target}</small>
                    </div>
                    <button disabled={busy} onClick={() => check("path")}>
                      {t("PATH’e ekle", "Add to PATH")}
                    </button>
                  </div>
                </article>
              ) : (
                <p>
                  {t(
                    "Kullandığın kabuk için bu klasörü PATH’e ekle.",
                    "Add this folder to your shell’s PATH.",
                  )}{" "}
                  <code>{report.dir}</code>
                </p>
              )}
            </>
          )}
          {example &&
            (!has("installed") || report.configured || has("ready")) && (
              <>
                <h2>{t("Terminalde dene", "Try in Terminal")}</h2>
                <article>
                  <div className={css.row}>
                    <code>{example} version</code>
                    <code>{example} status</code>
                  </div>
                </article>
              </>
            )}
          <p>
            {t(
              "Kontrol, uygulamanın görebildiği dosyalara dayanır. Terminaldeki takma adlar ve özel PATH ayarları farklı olabilir.",
              "The check uses files visible to the app. Shell aliases and custom PATH settings may differ.",
            )}
          </p>
        </>
      )}
    </div>
  );
}
