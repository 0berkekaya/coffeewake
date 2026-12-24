import { logCode } from "./Diagnostics";
import { version } from "../package.json";
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ExternalLink, ChevronDown, RefreshCw } from "lucide-react";
import css from "./App.module.css";
type Notices = {
  rows: {
    name: string;
    version: string;
    license: string;
    source?: string;
    ids: number[];
  }[];
  texts: string[];
};
type Result = {
  state: "new" | "current" | "empty" | "error";
  version?: string;
};
export function ReleaseSettings({
  tr,
  issue,
}: {
  tr: boolean;
  issue: () => void;
}) {
  const t = (trText: string, en: string) => (tr ? trText : en);
  const [checking, busy] = useState(false),
    [result, set] = useState<Result>(),
    [err, error] = useState("");
  async function check() {
    busy(true);
    error("");
    try {
      set(await invoke<Result>("check_release"));
    } catch {
      logCode(8001);
      set({ state: "error" });
    } finally {
      busy(false);
    }
  }
  function visit(page: string) {
    if (page === "bug") {
      issue();
      return;
    }
    error("");
    void invoke("project_link", { page }).catch(() =>
      error(t("Bağlantı açılamadı.", "Could not open link.")),
    );
  }
  return (
    <>
      <h2>{t("Sürüm", "Version")}</h2>
      <article className={css.links}>
        <div className={css.row}>
          <b>Coffeewake · {version} · Preview 2</b>
          <button disabled={checking} onClick={check}>
            <RefreshCw />
            {checking
              ? t("Kontrol ediliyor…", "Checking…")
              : t("Güncellemeleri kontrol et", "Check for updates")}
          </button>
        </div>
        {result && (
          <div className={css.row} role="status">
            {result.state === "new" ? (
              <>
                <span>
                  {t("Yeni sürüm", "New release")} · {result.version}
                </span>
                <button onClick={() => visit("release")}>
                  {t("Sürümü aç", "View release")}
                  <ExternalLink />
                </button>
              </>
            ) : result.state === "current" ? (
              t("Güncelsin.", "Up to date.")
            ) : result.state === "empty" ? (
              t(
                "Herkese açık kararlı sürüm bulunamadı.",
                "No public stable release found.",
              )
            ) : (
              t(
                "GitHub’a ulaşılamadı. Daha sonra tekrar dene.",
                "Could not check GitHub. Try again later.",
              )
            )}
          </div>
        )}
      </article>
      <h2>{t("Proje ve topluluk", "Project & community")}</h2>
      <article className={css.links}>
        {[
          ["home", t("GitHub deposu", "GitHub repository")],
          ["bug", t("Hata bildir", "Report a bug")],
          ["feature", t("Özellik öner", "Request a feature")],
          ["contributors", t("Katkıda bulunanlar", "Contributors")],
        ].map(([page, label]) => (
          <button key={page} onClick={() => visit(page)}>
            {label}
            <ExternalLink />
          </button>
        ))}
      </article>
      {result?.state === "error" && (
        <button onClick={issue}>
          CW-8001 · {t("Hata bildir", "Report bug")}
        </button>
      )}
      {err && <p role="alert">{err}</p>}
    </>
  );
}
export function DependencyLicenses({ tr }: { tr: boolean }) {
  const [data, set] = useState<Notices>(),
    [query, search] = useState(""),
    [failure, fail] = useState(false);
  return (
    <details
      onToggle={(e) => {
        if (e.currentTarget.open && !data)
          void invoke<string>("dependency_notices")
            .then((v) => set(JSON.parse(v)))
            .catch(() => fail(true));
      }}
    >
      <summary>
        {tr ? "Bağımlılık lisansları" : "Dependency licenses"}
        <span>
          {data?.rows.length}
          <ChevronDown />
        </span>
      </summary>
      {failure && (
        <p>{tr ? "Lisans listesi açılamadı." : "License list unavailable."}</p>
      )}
      {data && (
        <>
          <input
            className={css.search}
            placeholder={tr ? "Paket ara…" : "Search packages…"}
            aria-label={tr ? "Paket ara" : "Search packages"}
            type="search"
            value={query}
            onChange={(e) => search(e.target.value)}
          />
          {data.rows
            .filter((r) =>
              r.name.toLowerCase().includes(query.trim().toLowerCase()),
            )
            .map((r, i) => (
              <details key={r.name + r.version + i}>
                <summary>
                  {r.name} {r.version}
                  <span>{r.license}</span>
                </summary>
                {r.source && (
                  <p>
                    {tr ? "Kaynak" : "Source"} · {r.source}
                  </p>
                )}
                {r.ids.map((id) => (
                  <p key={id}>{data.texts[id]}</p>
                ))}
              </details>
            ))}
        </>
      )}
    </details>
  );
}
