import { InstallTabs } from "@/components/InstallTabs";
import { WaitlistForm } from "@/components/WaitlistForm";
import { REPO_URL, buildHomeGraph, buildPageMetadata } from "@/lib/seo";
import Link from "next/link";

export const metadata = buildPageMetadata({
  title: "ResmaPDF: MIT Rust PDF Compressor & Agent CLI",
  description:
    "Compress PDFs to an exact byte budget with proof. MIT-licensed Rust CLI featuring 3-layer MRC, TrueType union subsetting, and SSIMULACRA2 RDO.",
  path: "/",
  type: "website",
});

export default function HomePage() {
  const graph = buildHomeGraph();

  return (
    <div className="max-w-5xl mx-auto px-5 py-14 space-y-16">
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(graph) }}
      />

      <section className="space-y-6">
        <div className="inline-flex items-center gap-2 rounded-full border border-[#27272d] bg-[#161619] px-3 py-1 text-xs text-[#a1a1aa]">
          <span className="h-2 w-2 rounded-full bg-[#f5702e]" />
          <span>v0.1.0</span>
          <span>·</span>
          <span>MIT License</span>
          <span>·</span>
          <span>0 GPL / AGPL dependencies</span>
        </div>

        <h1 className="text-4xl sm:text-5xl font-bold tracking-tight text-[#f4f4f5] leading-[1.1] max-w-3xl">
          Compress PDFs to an exact{" "}
          <span className="text-[#f5702e]">byte budget, with proof.</span>
        </h1>

        <p className="text-base sm:text-lg text-[#a1a1aa] max-w-2xl">
          ResmaPDF (<code className="text-[#f4f4f5]">resma</code>) is a
          local-first, agent-native PDF toolkit written in Rust. It replaces
          blind DPI hammers with CTM effective-DPI solving, region-aware 3-layer
          MRC segmentation, TrueType union subsetting, and SSIMULACRA2
          rate-distortion optimization.
        </p>

        <div className="flex flex-wrap gap-3 pt-1">
          <Link
            href="/engineering/mrc-rdo"
            className="rounded-lg bg-[#f5702e] px-4 py-2.5 text-sm font-semibold text-[#0e0e10] hover:bg-[#ff8244] transition-colors"
          >
            Read the 200-PDF Engineering Post
          </Link>
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="rounded-lg border border-[#27272d] bg-[#161619] px-4 py-2.5 text-sm font-medium text-[#f4f4f5] hover:border-[#f5702e] transition-colors"
          >
            View MIT Source on GitHub
          </a>
          <a
            href="#macos-waitlist"
            className="rounded-lg border border-[#27272d] px-4 py-2.5 text-sm font-medium text-[#a1a1aa] hover:text-[#f4f4f5] transition-colors"
          >
            macOS App Beta
          </a>
        </div>

        <div className="pt-2 max-w-2xl">
          <InstallTabs />
        </div>
      </section>

      <section className="grid grid-cols-1 sm:grid-cols-3 gap-4">
        <div className="rounded-xl border border-[#27272d] bg-[#161619] p-5 space-y-1.5">
          <p className="text-2xl font-bold font-mono text-[#f4f4f5]">
            600 / 600
          </p>
          <p className="text-sm font-medium text-[#f4f4f5]">
            Zero failures, zero file growth
          </p>
          <p className="text-xs text-[#a1a1aa]">
            Verified across 200 public PDFs (257.3 MB) across lossless,
            balanced, and small presets, with 600 independent Poppler renders.
          </p>
        </div>
        <div className="rounded-xl border border-[#27272d] bg-[#161619] p-5 space-y-1.5">
          <p className="text-2xl font-bold font-mono text-[#f5702e]">
            4.75 MB -&gt; 66.4 KB
          </p>
          <p className="text-sm font-medium text-[#f4f4f5]">
            71.6x MRC with CER_delta 0.0007
          </p>
          <p className="text-xs text-[#a1a1aa]">
            Picture-excluding 3-layer CCITT Group 4 masks keep scanned text, red
            stamps, blue ink, and embedded color photos intact.
          </p>
        </div>
        <div className="rounded-xl border border-[#27272d] bg-[#161619] p-5 space-y-1.5">
          <p className="text-2xl font-bold font-mono text-[#f4f4f5]">0.86 s</p>
          <p className="text-sm font-medium text-[#f4f4f5]">
            Median compression latency
          </p>
          <p className="text-xs text-[#a1a1aa]">
            Parallelized per-image candidate evaluation via rayon with fused
            single-render SSIM and SSIMULACRA2 verification.
          </p>
        </div>
      </section>

      <section className="space-y-4">
        <div className="flex flex-col sm:flex-row sm:items-end justify-between gap-2">
          <div>
            <h2 className="text-xl font-semibold text-[#f4f4f5]">
              200 Real Public PDFs (257.3 MB)
            </h2>
            <p className="text-sm text-[#a1a1aa]">
              SHA-256 verified against the open arxiv, SafeDocs (cc), govdocs,
              and Internet Archive corpora.
            </p>
          </div>
          <Link
            href="/engineering/mrc-rdo"
            className="text-xs text-[#f5702e] hover:underline"
          >
            Full methodology &amp; CSV -&gt;
          </Link>
        </div>

        <div className="overflow-x-auto rounded-xl border border-[#27272d] bg-[#161619]">
          <table>
            <thead>
              <tr>
                <th>Engine</th>
                <th>License</th>
                <th>Total Saved</th>
                <th>Median SSIM</th>
                <th>Files Grown</th>
                <th>Notes</th>
              </tr>
            </thead>
            <tbody>
              <tr className="bg-[#1d1d22]">
                <td className="font-mono text-[#f4f4f5] font-semibold">
                  resma --preset balanced
                </td>
                <td>MIT</td>
                <td className="font-mono text-[#34d399]">55.32%</td>
                <td className="font-mono">1.0000</td>
                <td className="font-mono text-[#34d399]">0 / 200</td>
                <td className="text-[#a1a1aa]">
                  Median SSIMULACRA2 94.59 · 200/200 Poppler OK
                </td>
              </tr>
              <tr>
                <td className="font-mono text-[#f4f4f5]">
                  resma --preset lossless
                </td>
                <td>MIT</td>
                <td className="font-mono">18.35%</td>
                <td className="font-mono">1.0000</td>
                <td className="font-mono text-[#34d399]">0 / 200</td>
                <td className="text-[#a1a1aa]">
                  Beats qpdf (9.32%) and Ghostscript lossless (14.61%)
                </td>
              </tr>
              <tr>
                <td className="font-mono text-[#a1a1aa]">
                  Hyper Compress q150
                </td>
                <td>AGPL-3.0</td>
                <td className="font-mono">59.72%</td>
                <td className="font-mono">0.9990</td>
                <td className="font-mono">0 / 200</td>
                <td className="text-[#a1a1aa]">
                  No --target RDO or 3-layer MRC; Resma wins on IA scans
                </td>
              </tr>
              <tr>
                <td className="font-mono text-[#a1a1aa]">Ghostscript q150</td>
                <td>AGPL-3.0</td>
                <td className="font-mono">45.49%</td>
                <td className="font-mono">0.9890</td>
                <td className="font-mono text-red-400">59 / 200</td>
                <td className="text-[#a1a1aa]">
                  Grew 29.5% of files; drops structure on malformed inputs
                </td>
              </tr>
              <tr>
                <td className="font-mono text-[#a1a1aa]">
                  Apple Preview / Quartz*
                </td>
                <td>Proprietary</td>
                <td className="font-mono">13.55%</td>
                <td className="font-mono">N/A</td>
                <td className="font-mono text-red-400">16 / 30</td>
                <td className="text-[#a1a1aa]">
                  *30-PDF subset: grew 53.3% of files and crashed (SIGSEGV)
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>

      <section className="space-y-4">
        <h2 className="text-xl font-semibold text-[#f4f4f5]">
          Built for coding agents and strict pipelines
        </h2>
        <p className="text-sm text-[#a1a1aa] max-w-2xl">
          Companion to{" "}
          <a
            href="https://hoja.crafter.run"
            className="text-[#f4f4f5] underline"
          >
            hoja
          </a>
          : hoja reads and annotates; resma transforms and proves. Every command
          emits deterministic JSON receipts, atomic writes, and CI-ready exit
          codes.
        </p>
        <pre>
          <code>{`# Inspect byte breakdown, scan detection, and form fields
resma inspect contract.pdf --json

# Hit a strict 2 MB upload cap with SSIMULACRA2 proof
resma compress contract.pdf -o contract-2mb.pdf --target 2MB --receipt receipt.json

# Verify invariants in CI or an agent loop (exit 0 ok, 1 verify failed, 3 unreachable)
resma verify contract-2mb.pdf --max-size 2MB --pages 12 --against contract.pdf --min-ssim 0.95

# Low-token contact sheet for multimodal agent visual checks
resma sheet contract-2mb.pdf -o proof.png --cols 4 --cell-width 320`}</code>
        </pre>
      </section>

      <WaitlistForm source="home" />
    </div>
  );
}
