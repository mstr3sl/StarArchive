import { useState as state, useEffect, useRef, ReactNode } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  FilePlus2,
  FolderPlus,
  FolderOpen,
  Folder,
  PackageOpen,
  PackagePlus,
  Plus,
  Settings2,
  Sun,
  Moon,
  File,
  FileArchive,
  Search,
  ArrowUp,
  ArrowDown,
  ArrowRight,
  ChevronRight,
  X,
  ShieldCheck,
  LockKeyhole,
  Unlock,
  Info,
  RefreshCw,
  Eye,
  EyeOff,
  Pause,
  Play,
  ArchiveRestore,
  History,
  KeyRound,
  HardDrive,
  Check,
  AlertTriangle,
  SlidersHorizontal,
  FolderInput,
  Wrench,
  Layers,
} from "lucide-react";
import "./style.css";
import logo from "../../assets/star.svg?url";
import artwork from "./folder.svg?url";
type Entry = {
  path: string;
  dir: boolean;
  size: number;
  packed: number;
  mtime: number;
};
type Report = {
  path: string;
  format: string;
  entries: Entry[];
  cipher: string;
  private: boolean;
  bytes: number;
  packed: number;
};
type Action = {
  archive: string;
  action: string;
  output?: string;
  selected?: string[];
  inputs?: string[];
};
type Progress = {
  current: string;
  done: number;
  total: number;
  packed: number;
  files: number;
  count: number;
  seconds: number;
};
const leaf = (p: string) => p.split(/[\\/]/).pop() || p;
const parent = (p: string) => p.slice(0, p.length - leaf(p).length);
const size = (n: number) => {
  let i = 0;
  while (n >= 1024 && i < 5) {
    n /= 1024;
    i++;
  }
  return (
    n.toFixed(i && n < 100 ? 1 : 0) +
    " " +
    ["B", "KiB", "MiB", "GiB", "TiB", "PiB"][i]
  );
};
const ratio = (n: number, b: number) =>
  n && b ? ((100 * b) / n).toFixed(1) + "%" : "—";
const clock = (s: number) =>
  isFinite(s) ? Math.floor(s / 60) + "m " + Math.floor(s % 60) + "s" : "—";
const gen = () =>
  Array.from(
    crypto.getRandomValues(new Uint8Array(24)),
    (n) =>
      "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_"[
        n % 64
      ],
  ).join("");
const options = (list: string[]) =>
  list.map((item) => (
    <option value={item} key={item}>
      {item[0].toUpperCase() + item.slice(1)}
    </option>
  ));
const levels = ["store", "fastest", "fast", "normal", "maximum", "ultra"];
function Modal({
  title,
  children,
  close,
}: {
  title: string;
  children: ReactNode;
  close?: () => void;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    ref.current?.showModal();
  }, []);
  return (
    <dialog
      ref={ref}
      onCancel={(e) => {
        e.preventDefault();
        close?.();
      }}
    >
      <header>
        <h2>{title}</h2>
        {close && (
          <button aria-label="Close" className="icon" onClick={close}>
            <X />
          </button>
        )}
      </header>
      {children}
    </dialog>
  );
}
function App() {
  const [light, theme] = state(localStorage.theme === "light"),
    [recent, setRecent] = state<string[]>([]),
    [items, setItems] = state<Entry[]>([]),
    [report, setReport] = state<Report>(),
    [modal, show] = state(""),
    [error, fail] = state(""),
    [notice, tell] = state(""),
    [drop, drag] = state(false);
  const [dir, cd] = state(""),
    [q, query] = state(""),
    [sort, order] = state("path"),
    [asc, direction] = state(true),
    [selected, select] = state<string[]>([]),
    [path, setPath] = state(""),
    [level, preset] = state("normal"),
    [algorithm, algo] = state("auto"),
    [split, volume] = state(0),
    [solid, setSolid] = state(false),
    [recovery, recover] = state(false);
  const [encrypt, protect] = state(false),
    [pw, password] = state(""),
    [again, confirm] = state(""),
    [visible, reveal] = state(false),
    [keyfile, key] = state(""),
    [aes, cipher] = state(false),
    [pub, names] = state(false),
    [profile, security] = state(0),
    [mem, kdf] = state(64),
    [passes, iterations] = state(3);
  const [threads, cpu] = state(0),
    [memory, ram] = state(256),
    [max, limit] = state(Number(localStorage.limit) || 512),
    [files, maxFiles] = state(Number(localStorage.files) || 1500000);
  const [pending, queue] = state<Action>(),
    [progress, tick] = state<Progress>(),
    [paused, pause] = state(false),
    [busy, working] = state("");
  const active = useRef(false);
  const star = path.toLowerCase().endsWith(".star");
  const locked = !!report?.cipher && report.cipher !== "None";
  const clear = () => {
    password("");
    confirm("");
    reveal(false);
    key("");
  };
  const close = () => {
    clear();
    show("");
    fail("");
  };
  const reset = () => {
    select([]);
    cd("");
    query("");
    tell("");
    fail("");
  };
  const fresh = () => {
    reset();
    setItems([]);
    setReport(undefined);
    setPath("");
    protect(false);
    close();
  };
  const handle = (err: unknown) => fail(String(err));
  const pick = async (folder = false) => {
    try {
      let v = await open({ directory: folder, multiple: true });
      if (v) await add(v);
    } catch (e) {
      handle(e);
    }
  };
  const add = async (ps: string[], replace = false) => {
    let data = await invoke<[string, boolean, number, number][]>("describe", {
      paths: ps,
    });
    let all = replace ? [] : [...items];
    for (const [p, dir, n, t] of data)
      if (!all.some((e) => e.path === p))
        all.push({ path: p, dir, size: dir ? 0 : n, packed: 0, mtime: t });
    reset();
    setReport(undefined);
    setItems(all);
    if (!path || replace || !items.length)
      setPath(all[0].path.replace(/\.[^./\\]+$/, "") + ".star");
  };
  const browse = async () => {
    try {
      let p = await open();
      if (p) await request({ archive: p, action: "list" });
    } catch (e) {
      handle(e);
    }
  };
  async function request(a: Action) {
    if (active.current) return;
    try {
      if (
        await invoke<boolean>("protected", {
          path:
            a.action === "repair"
              ? a.archive.replace(/\.001$/, "") + ".recovery"
              : a.archive,
        })
      ) {
        queue(a);
        clear();
        show("unlock");
        fail("");
      } else await run(a, "", "");
    } catch (e) {
      handle(e);
    }
  }
  async function run(a: Action, secret: string, k: string) {
    if (active.current) return;
    active.current = true;
    working(a.action);
    tick(undefined);
    pause(false);
    close();
    reset();
    try {
      const job = { ...a, max_bytes: max * 2 ** 30, max_files: files };
      let r = await invoke<Report>("execute", {
        job,
        password: secret,
        keyfile: k || null,
      });
      if (a.action === "create" || a.action === "repair") {
        const result = r.path;
        setRecent((xs) =>
          [result, ...xs.filter((x) => x !== result)].slice(0, 8),
        );
        working("list");
        try {
          r = await invoke<Report>("execute", {
            job: {
              action: "list",
              archive: result,
              max_bytes: max * 2 ** 30,
              max_files: files,
            },
            password: secret,
            keyfile: k || null,
          });
        } catch (e) {
          throw Error("Saved to " + result + ". Unable to reopen. " + e);
        }
      }
      setReport(r);
      setItems([]);
      setPath("");
      setRecent((xs) =>
        [r.path, ...xs.filter((x) => x !== r.path)].slice(0, 8),
      );
      tell(
        (
          {
            create: "Archive created",
            test: "Archive test passed",
            extract: "Extraction complete",
            repair: "Recovered to " + r.path,
          } as Record<string, string>
        )[a.action] || "",
      );
    } catch (e) {
      handle(e);
    } finally {
      active.current = false;
      working("");
    }
  }
  const extract = async (here = false) => {
    if (!report) return;
    try {
      let output = here ? parent(report.path) : await open({ directory: true });
      if (output)
        await request({
          action: "extract",
          archive: report.path,
          output,
          selected,
        });
    } catch (e) {
      handle(e);
    }
  };
  const config = () => {
    fail("");
    show("create");
  };
  const create = () => {
    if (!/\.(star|zip|tar)$/i.test(path))
      return fail("Use a .star, .zip or .tar extension.");
    if (star && encrypt && ((!pw && !keyfile) || pw !== again))
      return fail(
        "Supply a keyfile or password and make sure both passwords match.",
      );
    if (encrypt && !star)
      return fail(
        "Encryption requires STAR. Switch back to STAR and disable encryption before exporting to ZIP or TAR.",
      );
    if (star && (!Number.isInteger(split) || split < 0))
      return fail("Choose a whole number of MiB for the volume size.");
    let is = star && encrypt;
    let job = {
      action: "create",
      archive: path,
      inputs: items.map((x) => x.path),
      level,
      algorithm: star ? algorithm : "auto",
      split: star ? split * 1048576 : 0,
      solid: star && solid,
      recovery: star && recovery,
      threads,
      memory,
      aes,
      visible_names: pub,
      kdf_mib: mem,
      iterations: passes,
    };
    run(job, is ? pw : "", is ? keyfile : "");
  };
  const start = async (args: string[]) => {
    if (!args.length) return;
    const [a, b] = args;
    if (a === "--add" || a === "--encrypt" || a === "--quick") {
      await add([b], true);
      protect(a === "--encrypt");
      if (a === "--quick") {
        await run(
          { action: "create", archive: b + ".star", inputs: [b] },
          "",
          "",
        );
        return;
      }
      config();
    } else if (a === "--test" || a === "--here" || a === "--extract")
      await request({
        archive: b,
        action: a === "--test" ? "test" : "extract",
        output: a === "--here" ? parent(b) : undefined,
      });
    else await request({ archive: a, action: "list" });
  };
  useEffect(() => {
    const startup = () => invoke<string[]>("startup").then(start).catch(handle);
    const finder = listen("finder-open", startup);
    finder.then(startup).catch(handle);
    const p = listen<Progress>("progress", (e) => tick(e.payload));
    return () => {
      p.then((f) => f());
      finder.then((f) => f());
    };
  }, []);
  useEffect(() => {
    const p = getCurrentWebview().onDragDropEvent(({ payload: e }) => {
      if (busy) return;
      drag(e.type === "enter" || e.type === "over");
      if (e.type === "drop") {
        let ps = e.paths;
        if (modal === "create" || modal === "unlock") {
          if (ps.length === 1 && (modal === "unlock" || encrypt)) key(ps[0]);
          return;
        }
        if (modal) return;
        if (
          ps.length === 1 &&
          /\.(star|001|zip|7z|rar|tar|gz|xz|bz2|zst|tgz)$/i.test(ps[0])
        )
          request({ archive: ps[0], action: "list" });
        else add(ps, !!report).catch(handle);
      }
    });
    const shortcut = (e: KeyboardEvent) => {
      if (busy || modal) return;
      if (e.ctrlKey || e.metaKey) {
        if (e.key === "o") browse();
        if (e.key === "n") fresh();
        if (e.key === "f") document.getElementById("search")?.focus();
      }
    };
    window.addEventListener("keydown", shortcut);
    return () => {
      p.then((f) => f());
      window.removeEventListener("keydown", shortcut);
    };
  });
  const action = (action: string) => request({ action, archive: report!.path });
  const command = (value: number) => {
    pause(value === 1);
    invoke("control", { value }).catch(handle);
  };
  const rows = new Map<string, Entry>();
  for (const e of report?.entries || items) {
    if (!report) {
      rows.set(e.path, e);
      continue;
    }
    if (!e.path.startsWith(dir)) continue;
    let rest = e.path.slice(dir.length);
    if (q && !rest.toLowerCase().includes(q.toLowerCase())) continue;
    if (!q && rest.includes("/")) {
      let p = dir + rest.split("/")[0];
      if (!rows.has(p))
        rows.set(p, { path: p, dir: true, size: 0, mtime: 0, packed: 0 });
    } else rows.set(e.path, e);
  }
  const type = (e: Entry) =>
    e.dir
      ? "Folder"
      : leaf(e.path).includes(".")
        ? leaf(e.path).split(".").pop()!.toUpperCase()
        : "File";
  const val = (e: Entry) =>
    sort === "type"
      ? type(e)
      : sort === "ratio"
        ? e.packed / (e.size || 1)
        : sort === "path"
          ? leaf(e.path).toLowerCase()
          : e[sort as keyof Entry];
  const sorted = Array.from(rows.values()).sort(
    (a, b) =>
      Number(b.dir) - Number(a.dir) ||
      (asc ? 1 : -1) * (val(a) > val(b) ? 1 : val(a) < val(b) ? -1 : 0),
  );
  const status = error || notice;
  const msg = status && (
    <div role="alert" className={"message " + (error ? "error" : "")}>
      {error ? <AlertTriangle /> : <Check />}
      <span>{status}</span>
      <button
        className="icon"
        onClick={() => {
          fail("");
          tell("");
        }}
      >
        <X />
      </button>
    </div>
  );
  const strength = Math.min(
    4,
    Math.floor(pw.length / 5) +
      (pw.length >= 12 && /[^a-zA-Z]/.test(pw) ? 1 : 0),
  );
  const auth = (creating: boolean) => (
    <>
      <div className="row">
        <label>
          Password
          <div className="input">
            <input
              type={visible ? "text" : "password"}
              value={pw}
              onChange={(e) => password(e.target.value)}
              autoComplete="off"
              placeholder="Optional with keyfile"
            />
            <button
              className="icon"
              title="Toggle visibility"
              onClick={() => reveal(!visible)}
            >
              {visible ? <EyeOff /> : <Eye />}
            </button>
            {creating && (
              <button
                className="icon"
                title="Generate password"
                onClick={() => {
                  const s = gen();
                  password(s);
                  confirm(s);
                  reveal(true);
                }}
              >
                <RefreshCw />
              </button>
            )}
          </div>
        </label>
        {creating && (
          <label>
            Confirm password
            <input
              type={visible ? "text" : "password"}
              value={again}
              onChange={(e) => confirm(e.target.value)}
              autoComplete="off"
            />
          </label>
        )}
      </div>
      {creating && pw && (
        <div className="strength">
          <meter min={0} max={4} value={strength} />
          {["Very short", "Short", "Fair", "Good length", "Long"][strength]}
        </div>
      )}
      <div className="row">
        <button
          onClick={() =>
            open()
              .then((p) => p && key(p))
              .catch(handle)
          }
        >
          <KeyRound />
          {keyfile ? leaf(keyfile) : "Choose keyfile"}
        </button>
        {keyfile && (
          <button className="icon" onClick={() => key("")}>
            <X />
          </button>
        )}
      </div>
    </>
  );
  const p = progress,
    speed = p ? p.done / p.seconds : 0;
  const [page, paginate] = state(0);
  useEffect(() => paginate(0), [q, dir, report, items, sort, asc]);
  return (
    <div className={"app " + (light ? "light" : "")}>
      <aside>
        <div className="brand">
          <img src={logo} />
          StarArchive
        </div>
        <button className={!report ? "current" : ""} onClick={fresh}>
          <Plus />
          New archive<kbd>Ctrl N</kbd>
        </button>
        <button onClick={browse}>
          <FolderOpen />
          Open archive<kbd>Ctrl O</kbd>
        </button>
        <div className="recent">
          <small>
            <History /> Recent archives
          </small>
          {recent.length ? (
            recent.map((x) => (
              <button
                key={x}
                title={x}
                className={x === report?.path ? "current" : ""}
                onClick={() => request({ archive: x, action: "list" })}
              >
                <FileArchive />
                <span>{leaf(x)}</span>
              </button>
            ))
          ) : (
            <p>Archives you open will appear here for this session.</p>
          )}
        </div>
        <button onClick={() => show("settings")}>
          <Settings2 />
          Settings
        </button>
        <div className="local">
          <ShieldCheck />
          Local processing
        </div>
      </aside>
      <main className={drop ? "drag" : ""}>
        <header>
          <div>
            <h1 title={report?.path}>
              {report ? leaf(report.path) : "New archive"}
            </h1>
            <p>
              {report
                ? report.format +
                  "  ·  " +
                  report.entries.length +
                  (report.entries.length === 1
                    ? " entry  ·  "
                    : " entries  ·  ") +
                  size(report.packed)
                : "Compress. Encrypt. Protect."}
            </p>
          </div>
          <button
            className="icon"
            title="Switch theme"
            onClick={() => {
              localStorage.theme = light ? "dark" : "light";
              theme(!light);
            }}
          >
            {light ? <Moon /> : <Sun />}
          </button>
        </header>
        {!modal && msg}
        {report ? (
          <>
            <section className="row toolbar">
              <button className="primary" onClick={() => extract()}>
                <ArchiveRestore />
                Extract {selected.length ? "selected" : "all"}
              </button>
              <button onClick={() => extract(true)}>
                <FolderInput />
                Extract here
              </button>
              <button onClick={() => action("test")}>
                <ShieldCheck />
                Test
              </button>
              <button onClick={() => show("info")}>
                <Info />
                Info
              </button>
              <div className="input search">
                <Search />
                <input
                  id="search"
                  placeholder="Search"
                  value={q}
                  onChange={(e) => query(e.target.value)}
                />
              </div>
            </section>
            <nav>
              <button
                onClick={() => {
                  reset();
                }}
              >
                <HardDrive />
                Root
              </button>
              {dir
                .split("/")
                .filter(Boolean)
                .map((s, i) => (
                  <button
                    key={i}
                    onClick={() => {
                      reset();
                      cd(
                        dir
                          .split("/")
                          .slice(0, i + 1)
                          .join("/") + "/",
                      );
                    }}
                  >
                    <ChevronRight />
                    {s}
                  </button>
                ))}
            </nav>
          </>
        ) : (
          <section className="row toolbar">
            <button onClick={() => pick()}>
              <FilePlus2 />
              Add files
            </button>
            <button onClick={() => pick(true)}>
              <FolderPlus />
              Add folder
            </button>
            {items.length > 0 && (
              <button onClick={() => setItems([])}>Clear</button>
            )}
            <span className="end">
              {items.length} {items.length === 1 ? "item" : "items"}
            </span>
          </section>
        )}
        {!report && !items.length ? (
          <div className="empty">
            <img src={artwork} />
            <h2>Drop files and folders here</h2>
            <p>Choose what to include in your new archive.</p>
            <button className="primary" onClick={() => pick()}>
              <Plus />
              Choose files
            </button>
            <button className="link" onClick={browse}>
              <PackageOpen />
              Open an existing archive
            </button>
          </div>
        ) : (
          <div className="grid">
            <table>
              <thead>
                <tr>
                  {Object.entries(
                    report
                      ? {
                          path: "Name",
                          size: "Size",
                          packed: "Packed",
                          ratio: "Ratio",
                          type: "Type",
                          mtime: "Modified",
                        }
                      : {
                          path: "Name",
                          size: "Size",
                          type: "Type",
                          mtime: "Modified",
                        },
                  ).map(([k, v]) => (
                    <th key={k}>
                      <button
                        onClick={() => {
                          order(k);
                          direction(k === sort ? !asc : true);
                        }}
                      >
                        {v}
                        {k === sort && (asc ? <ArrowUp /> : <ArrowDown />)}
                      </button>
                    </th>
                  ))}
                  <th>{report ? locked ? <LockKeyhole /> : <Unlock /> : ""}</th>
                </tr>
              </thead>
              <tbody>
                {sorted.slice(page * 250, page * 250 + 250).map((e) => (
                  <tr
                    key={e.path}
                    className={selected.includes(e.path) ? "chosen" : ""}
                  >
                    <td>
                      <div className="name">
                        {report && (
                          <input
                            aria-label={"Select " + e.path}
                            type="checkbox"
                            checked={selected.includes(e.path)}
                            onChange={(ev) =>
                              select(
                                ev.target.checked
                                  ? [...selected, e.path]
                                  : selected.filter((s) => s !== e.path),
                              )
                            }
                          />
                        )}
                        <button
                          title={e.path}
                          onClick={() => {
                            if (report && e.dir) {
                              reset();
                              cd(e.path + "/");
                            } else if (report)
                              select(
                                selected.includes(e.path)
                                  ? selected.filter((x) => x !== e.path)
                                  : [...selected, e.path],
                              );
                            else tell(e.path);
                          }}
                        >
                          {e.dir ? <Folder className="folder" /> : <File />}
                          <span>{q ? e.path : leaf(e.path)}</span>
                        </button>
                      </div>
                    </td>
                    <td>{e.dir ? "—" : size(e.size)}</td>
                    {report && (
                      <>
                        <td>{e.packed ? size(e.packed) : "—"}</td>
                        <td>{ratio(e.size, e.packed)}</td>
                      </>
                    )}
                    <td>{type(e)}</td>
                    <td>
                      {e.mtime
                        ? new Date(e.mtime * 1000).toLocaleDateString()
                        : "—"}
                    </td>
                    <td>
                      {report ? (
                        locked ? (
                          <LockKeyhole />
                        ) : (
                          ""
                        )
                      ) : (
                        <button
                          title="Remove"
                          className="icon"
                          onClick={() => setItems(items.filter((x) => x !== e))}
                        >
                          <X />
                        </button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
            {!sorted.length && <p className="center">No items found</p>}
          </div>
        )}
        {sorted.length > 250 && (
          <div className="row">
            <button disabled={page === 0} onClick={() => paginate(page - 1)}>
              Previous
            </button>
            {page + 1} / {Math.ceil(sorted.length / 250)}
            <button
              disabled={(page + 1) * 250 >= sorted.length}
              onClick={() => paginate(page + 1)}
            >
              Next
            </button>
          </div>
        )}
        <footer>
          {report ? (
            <>
              <span>
                {selected.length
                  ? selected.length + " selected"
                  : size(report.bytes) + " original"}{" "}
                · {locked ? report.cipher : "Unencrypted"}
              </span>
              {selected.length > 0 && (
                <button onClick={() => select([])}>Clear selection</button>
              )}
            </>
          ) : (
            <>
              <Layers />
              <span>Compression</span>
              <select
                aria-label="Compression"
                value={level}
                onChange={(e) => preset(e.target.value)}
              >
                {options(levels)}
              </select>
              <button
                disabled={!items.length}
                className="primary end"
                onClick={config}
              >
                Create archive
                <ArrowRight />
              </button>
            </>
          )}
        </footer>
      </main>
      {modal === "create" && (
        <Modal title="Create archive" close={close}>
          <section className="form">
            <label>
              Archive destination
              <div className="input">
                <input value={path} onChange={(e) => setPath(e.target.value)} />
                <button
                  className="icon"
                  title="Save as"
                  onClick={() =>
                    save({
                      defaultPath: path,
                      filters: ["star", "zip", "tar"].map((x) => ({
                        name: x.toUpperCase(),
                        extensions: [x],
                      })),
                    })
                      .then((p) => p && setPath(p))
                      .catch(handle)
                  }
                >
                  <FolderOpen />
                </button>
              </div>
            </label>
            <div className="row">
              <label>
                Format
                <select
                  value={path.split(".").pop()?.toLowerCase()}
                  onChange={(e) =>
                    setPath(
                      path.replace(/\.[^./\\]*$/, "") + "." + e.target.value,
                    )
                  }
                >
                  {options(["star", "zip", "tar"])}
                </select>
              </label>
              {star && (
                <label>
                  Algorithm
                  <select
                    value={algorithm}
                    onChange={(e) => algo(e.target.value)}
                  >
                    {options([
                      "auto",
                      "zstd",
                      "lzma2",
                      "lz4",
                      "deflate",
                      "store",
                    ])}
                  </select>
                </label>
              )}
              {!path.toLowerCase().endsWith(".tar") && (
                <label>
                  Level
                  <select
                    value={level}
                    onChange={(e) => preset(e.target.value)}
                  >
                    {options(levels)}
                  </select>
                </label>
              )}
            </div>
            {star && (
              <>
                <details>
                  <summary>
                    <SlidersHorizontal />
                    Advanced compression
                  </summary>
                  <div className="row">
                    <label>
                      Threads · 0 auto
                      <input
                        type="number"
                        min={0}
                        max={128}
                        value={threads}
                        onChange={(e) => cpu(+e.target.value)}
                      />
                    </label>
                    <label>
                      Worker budget (MiB)
                      <input
                        type="number"
                        min={64}
                        value={memory}
                        onChange={(e) => ram(+e.target.value)}
                      />
                    </label>
                    <label>
                      Split MiB · 0 off
                      <input
                        type="number"
                        min={0}
                        value={split}
                        onChange={(e) => volume(+e.target.value)}
                      />
                    </label>
                  </div>
                  <label>
                    <input
                      type="checkbox"
                      checked={solid}
                      onChange={(e) => setSolid(e.target.checked)}
                    />
                    Group small files in solid blocks
                  </label>
                  <label>
                    <input
                      type="checkbox"
                      checked={recovery}
                      onChange={(e) => recover(e.target.checked)}
                    />
                    Recovery copy (+100% disk space)
                  </label>
                </details>
                <label className="lock">
                  <LockKeyhole />
                  Encrypt archive
                  <input
                    type="checkbox"
                    checked={encrypt}
                    onChange={(e) => protect(e.target.checked)}
                  />
                </label>
                {encrypt && (
                  <>
                    {auth(true)}
                    <div className="row">
                      <label>
                        Cipher
                        <select
                          value={+aes}
                          onChange={(e) => cipher(!!+e.target.value)}
                        >
                          <option value="0">XChaCha20-Poly1305</option>
                          <option value="1">AES-256-GCM</option>
                        </select>
                      </label>
                      <label>
                        Argon2id profile
                        <select
                          value={profile}
                          onChange={(e) => {
                            let i = +e.target.value;
                            security(i);
                            if (i < 3) {
                              kdf([64, 256, 512][i]);
                              iterations([3, 4, 6][i]);
                            }
                          }}
                        >
                          {[
                            "Standard · 64 MiB",
                            "High · 256 MiB",
                            "Extreme · 512 MiB",
                            "Custom",
                          ].map((s, i) => (
                            <option key={s} value={i}>
                              {s}
                            </option>
                          ))}
                        </select>
                      </label>
                    </div>
                    {profile === 3 && (
                      <div className="row">
                        <label>
                          Memory (64–512 MiB)
                          <input
                            type="number"
                            value={mem}
                            onChange={(e) => kdf(+e.target.value)}
                          />
                        </label>
                        <label>
                          Iterations (3–8)
                          <input
                            type="number"
                            value={passes}
                            onChange={(e) => iterations(+e.target.value)}
                          />
                        </label>
                      </div>
                    )}
                    <label>
                      <input
                        type="checkbox"
                        checked={!pub}
                        onChange={(e) => names(!e.target.checked)}
                      />
                      Encrypt filenames and folders
                    </label>
                    <p className="warn">
                      Losing your password or keyfile can permanently lock you
                      out. Keep them safe. There is no reset.
                    </p>
                  </>
                )}
                <p>
                  Estimated working memory ~
                  {Math.max(
                    encrypt ? mem : 0,
                    64 *
                      Math.min(
                        threads || navigator.hardwareConcurrency || 4,
                        Math.floor(memory / 64),
                      ),
                  )}{" "}
                  MiB plus file index and interface.
                </p>
              </>
            )}
          </section>
          {msg}
          <footer>
            <button onClick={close}>Cancel</button>
            <button className="primary" onClick={create}>
              <PackagePlus />
              Create archive
            </button>
          </footer>
        </Modal>
      )}
      {modal === "unlock" && (
        <Modal title="Unlock archive" close={close}>
          <section className="form">
            <p>{leaf(pending!.archive)}</p>
            {auth(false)}
          </section>
          {msg}
          <footer>
            <button onClick={close}>Cancel</button>
            <button
              className="primary"
              onClick={() => run(pending!, pw, keyfile)}
            >
              Unlock
            </button>
          </footer>
        </Modal>
      )}
      {modal === "settings" && (
        <Modal title="Settings" close={close}>
          <section className="form">
            <label>
              Appearance
              <select
                value={light ? "light" : "dark"}
                onChange={(e) => {
                  theme(e.target.value === "light");
                  localStorage.theme = e.target.value;
                }}
              >
                {options(["dark", "light"])}
              </select>
            </label>
            <h3>Extraction limits</h3>
            <p>
              Opening or extracting an archive above either limit will stop the
              operation. Raise limits only for trusted sources.
            </p>
            <div className="row">
              <label>
                Expanded size (GiB)
                <input
                  type="number"
                  min="1"
                  max="1048576"
                  value={max}
                  onChange={(e) => {
                    limit(+e.target.value);
                    localStorage.limit = e.target.value;
                  }}
                />
              </label>
              <label>
                Maximum entries
                <input
                  type="number"
                  value={files}
                  min="1"
                  max="1500000"
                  onChange={(e) => {
                    maxFiles(+e.target.value);
                    localStorage.files = e.target.value;
                  }}
                />
              </label>
            </div>
            <p>StarArchive 0.2.0 · Offline processing · No telemetry</p>
          </section>
          <footer>
            <button onClick={close}>Done</button>
          </footer>
        </Modal>
      )}
      {modal === "info" && report && (
        <Modal title="Archive information" close={close}>
          <section className="form">
            <p>{report.path}</p>
            {Object.entries({
              Format: report.format,
              Entries: report.entries.length,
              Original: size(report.bytes),
              Packed: size(report.packed),
              Ratio: ratio(report.bytes, report.packed),
              Encryption: report.cipher || "None",
              Filenames: report.private ? "Encrypted" : "Visible",
            }).map(([k, v]) => (
              <div key={k} className="row">
                {k}
                <strong className="end">{v}</strong>
              </div>
            ))}
          </section>
          <footer>
            {report.format.startsWith("STAR") && (
              <button
                onClick={() => {
                  close();
                  action("repair");
                }}
              >
                <Wrench />
                Repair from recovery copy
              </button>
            )}
            <button onClick={close}>Done</button>
          </footer>
        </Modal>
      )}
      {busy && (
        <Modal
          title={
            paused
              ? "Paused"
              : (
                  {
                    list: "Opening archive",
                    test: "Testing archive",
                    create: "Creating archive",
                    extract: "Extracting files",
                    repair: "Recovering archive",
                  } as Record<string, string>
                )[busy]
          }
        >
          <section className="form">
            <p>{p?.current || "Preparing…"}</p>
            <progress value={p?.total ? p.done / p.total : undefined} max={1} />
            {p && (
              <>
                <div className="row">
                  <b>
                    {p.files} / {p.count || "—"} entries
                  </b>
                  <span className="end">
                    {p.total ? Math.floor((100 * p.done) / p.total) + "%" : ""}
                  </span>
                </div>
                <p>
                  {size(p.done)} of {size(p.total)} · {size(speed || 0)}/s ·{" "}
                  {size(p.packed)} packed · {ratio(p.done, p.packed)}
                </p>
                <p>
                  {clock(p.seconds)} elapsed ·{" "}
                  {p.total ? clock((p.total - p.done) / speed) : "—"} remaining
                </p>
              </>
            )}
          </section>
          <footer>
            <button onClick={() => command(2)}>Cancel</button>
            <button onClick={() => command(paused ? 0 : 1)}>
              {paused ? <Play /> : <Pause />}
              {paused ? "Resume" : "Pause"}
            </button>
          </footer>
        </Modal>
      )}
    </div>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
