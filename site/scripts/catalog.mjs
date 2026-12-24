import { execFileSync } from "node:child_process";
import {
  readFileSync,
  writeFileSync,
  mkdtempSync,
  rmSync,
  existsSync,
  readdirSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { createHash } from "node:crypto";
import { repo } from "./config.mjs";
export const formats = ["arch", "deb", "rpm", "appimage"];
const ext = {
  arch: ".pkg.tar.zst",
  deb: ".deb",
  rpm: ".rpm",
  appimage: ".AppImage",
};
export const tagPattern = /^v(\d+)\.(\d+)\.(\d+)-([1-9]\d*)$/;
export function compare(a, b) {
  const x = a.tag.match(tagPattern),
    y = b.tag.match(tagPattern);
  for (let i = 1; i <= 4; i++) if (+x[i] !== +y[i]) return +y[i] - x[i];
  return 0;
}
function ensure(ok, why) {
  if (!ok) throw new Error(why);
}
const content = "content/releases";
const json = (f) => JSON.parse(readFileSync(f, "utf8"));
const gh = (...args) =>
  execFileSync("gh", args, { encoding: "utf8", maxBuffer: 16777216 });
const digest = (path) =>
  createHash("sha256").update(readFileSync(path)).digest("hex");
export function validate(data, release, plan, withdrawals = []) {
  const { tag, packages } = data;
  ensure(
    tagPattern.test(tag) &&
      tag === release.tag_name &&
      data.schemaVersion === 1 &&
      data.checksums === "SHA256SUMS" &&
      data.sourceArchive ===
        "starr-keymapper-" + tag.slice(1) + "-source.tar.gz" &&
      data.notes?.ru === "notes.ru.md" &&
      data.notes?.en === "notes.en.md" &&
      (!plan.pilot || tag === "v0.4.1-1") &&
      tag === "v" + data.version + "-" + data.revision &&
      /^[a-f0-9]{40}$/.test(data.sourceCommit),
    "Invalid release",
  );
  ensure(
    !release.draft && !release.prerelease && Date.parse(release.published_at),
    "Unpublished release",
  );
  const ids = new Set(),
    names = new Set();
  const url = `https://github.com/${repo}/releases`;
  function asset(name, sha, size) {
    const a = release.assets.find((a) => a.name === name);
    ensure(
      /^[\w.-]+$/.test(name) &&
        !names.has(name) &&
        a?.state === "uploaded" &&
        a.size > 0 &&
        a.browser_download_url === `${url}/download/${tag}/${name}`,
      "Invalid asset " + name,
    );
    names.add(name);
    if (sha)
      ensure(
        /^[0-9a-f]{64}$/.test(sha) &&
          a.digest === "sha256:" + sha &&
          size === a.size,
        "Wrong hash or size " + name,
      );
    return a;
  }
  const packagesOut = packages.map((p) => {
    const f = p.format;
    ensure(
      formats.includes(f) &&
        p.fileName.endsWith(ext[f]) &&
        !ids.has(p.assetKey) &&
        p.assetKey === f + "-" + p.arch &&
        p.fileName.includes(tag.slice(1)) &&
        p.installPageId === "install/" + f &&
        p.status === "available" &&
        p.compatibility.length &&
        p.compatibility.every(
          (c) =>
            c.session && c.distribution && c.image && c.runtime === c.image,
        ),
      "Invalid platform " + f,
    );
    ids.add(p.assetKey);
    const approval = plan.packages.find((a) => a.fileName === p.fileName);
    ensure(
      approval?.sha256 === p.sha256 &&
        approval.arch === p.arch &&
        approval.format === f &&
        JSON.stringify(approval.compatibility) ===
          JSON.stringify(p.compatibility),
      "Unapproved package " + p.fileName,
    );
    const w = withdrawals.find(
      (w) => w.tag === tag && (!w.assetKey || w.assetKey === p.assetKey),
    );
    if (w)
      return { ...p, status: "withdrawn", reason: w.reason, downloadUrl: null };
    const a = asset(p.fileName, p.sha256, p.bytes);
    return { ...p, downloadUrl: a.browser_download_url, assetId: a.id };
  });
  ensure(
    packages.length === plan.packages.length &&
      (plan.pilot ||
        formats.every((f) => packages.some((p) => p.format === f))),
    "Incomplete set",
  );
  for (const name of ["release.json", "notes.ru.md", "notes.en.md"])
    asset(name);
  // Keep the published manifest intact. Later tests apply only to the named
  // binaries and desktop sessions, after the original approvals have matched.
  for (const check of plan.additionalChecks ?? []) {
    const { version, distribution, session, assets } = check;
    ensure(
      typeof version === "string" &&
        /^\d+\.\d+\.\d+-[1-9]\d*$/.test(version) &&
        Array.isArray(assets) &&
        assets.length,
      "Invalid DroidLoom check for " + tag,
    );
    for (const key of assets) {
      const pkg = packagesOut.find((p) => p.assetKey === key);
      const target = pkg?.compatibility.filter(
        (c) => c.distribution === distribution && c.session === session,
      );
      ensure(
        target?.length && !target.some((c) => c.runtime === version),
        "Unknown or duplicate DroidLoom check for " + key,
      );
      pkg.compatibility = [
        ...pkg.compatibility,
        { distribution, session, runtime: version, image: version },
      ].sort((a, b) =>
        b.runtime.localeCompare(a.runtime, "en", { numeric: true }),
      );
    }
  }
  return {
    ...data,
    packages: packagesOut,
    pilot: !!plan.pilot,
    publishedAt: release.published_at,
    releaseId: release.id,
    releaseUrl: url + "/tag/" + tag,
    source: asset(data.sourceArchive).browser_download_url,
    sums: asset(data.checksums).browser_download_url,
  };
}
export function select(list) {
  const ready = list
    .filter(
      (r) =>
        r.packages.length && r.packages.every((p) => p.status === "available"),
    )
    .sort(compare);
  return ready.find((r) => !r.pilot) ?? ready[0] ?? null;
}
export function catalog(mode) {
  const withdrawals = json("content/withdrawals.json");
  for (const entry of withdrawals) {
    ensure(
      tagPattern.test(entry.tag) && entry.reason?.en && entry.reason?.ru,
      "Withdrawals need a tag and bilingual reason",
    );
  }
  const offline = mode !== "production";
  const releases = offline
    ? json("tests/fixtures/github.json")
    : JSON.parse(
        gh(
          "api",
          "--paginate",
          "--slurp",
          "repos/" + repo + "/releases?per_page=100",
        ),
      ).flat();
  const published = releases.filter(
    (r) => tagPattern.test(r.tag_name) && !r.draft && !r.prerelease,
  );
  const list = [];
  const tmp = mkdtempSync(tmpdir() + "/starr-");
  try {
    for (const r of published) {
      const tag = r.tag_name,
        dir = content + "/" + tag;
      let data;
      if (offline) data = json("tests/fixtures/" + tag + ".json");
      else {
        const path = tmp + "/" + tag;
        for (const a of r.assets)
          ensure(
            /^[a-zA-Z0-9][a-zA-Z0-9_.-]*$/.test(a.name),
            "Unexpected asset name",
          );
        gh("release", "download", tag, "--repo", repo, "-D", path);

        for (const a of r.assets)
          ensure(
            a.digest === "sha256:" + digest(path + "/" + a.name),
            "Incorrect asset hash",
          );
        data = json(path + "/release.json");
        const commit = JSON.parse(
          gh("api", "repos/" + repo + "/commits/" + tag),
        ).sha;
        ensure(data.sourceCommit === commit, "Source tag has moved");
        validate(data, r, json(dir + "/release-input.json"), withdrawals);

        for (const l of ["ru", "en"])
          ensure(
            digest(dir + "/notes." + l + ".md") ===
              digest(path + "/notes." + l + ".md"),
            "Notes differ " + tag,
          );
        const sums = readFileSync(path + "/SHA256SUMS", "utf8")
          .trim()
          .split("\n");
        for (const name of [
          ...data.packages.map((p) => p.fileName),
          data.sourceArchive,
        ]) {
          if (
            !existsSync(path + "/" + name) &&
            withdrawals.some((w) => w.tag === tag)
          )
            continue;
          ensure(
            sums.includes(digest(path + "/" + name) + "  " + name),
            "Incorrect checksum " + name,
          );
        }
      }
      list.push(
        validate(data, r, json(dir + "/release-input.json"), withdrawals),
      );
    }
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
  for (const tag of readdirSync(content)) {
    if (
      !list.some((r) => r.tag === tag) &&
      !existsSync(content + "/" + tag + "/release-input.json")
    ) {
      ensure(tagPattern.test(tag), "Invalid historical tag");
      list.push({
        tag,
        packages: [],
        publishedAt: "2026-12-12",
        historical: true,
      });
    }
  }
  list.sort(compare);
  const current = select(list);
  if (process.env.EXPECTED_TAG)
    ensure(
      current?.tag === process.env.EXPECTED_TAG,
      "Unexpected active version",
    );
  const output = { repo, list, current, fixture: offline };
  writeFileSync(".build/catalog.json", JSON.stringify(output, null, 2));
  return output;
}
