import { Bench } from "@/components/Bench";
import { InstallLine, InstallTabs } from "@/components/InstallTabs";
import { PlateMark } from "@/components/PlateMark";
import { ReamChart } from "@/components/ReamChart";
import { ReceiptSlip } from "@/components/ReceiptSlip";
import { PressFrame } from "@/components/RegMark";
import { ScanCompare } from "@/components/ScanCompare";
import { SmoothScroll } from "@/components/SmoothScroll";
import { WaitlistForm } from "@/components/WaitlistForm";
import { buildHomeGraph, buildPageMetadata } from "@/lib/seo";
import Link from "next/link";

export const metadata = buildPageMetadata({
  title: "ResmaPDF: MIT Rust PDF Compressor & Agent CLI",
  description:
    "ResmaPDF is an MIT Rust CLI that compresses PDFs at or below a size cap when reachable, then checks the output with SSIM and SSIMULACRA2.",
  path: "/",
  type: "website",
});

const PROOF_STATS = [
  { k: "Failures", v: "0 / 597" },
  { k: "Files grown", v: "0 / 597" },
  { k: "Sampled Poppler checks", v: "597 / 597" },
  { k: "Balanced median time", v: "0.87 s" },
  { k: "Balanced median SSIM", v: "1.0000" },
  { k: "Balanced median SSIMULACRA2", v: "94.03" },
];

export default function HomePage() {
  const graph = buildHomeGraph();

  return (
    <div className="home">
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(graph) }}
      />
      <SmoothScroll />

      <Bench />

      <section className="chapter chapter--table" aria-labelledby="scans-title">
        <PressFrame />
        <div className="chapter__head">
          <p className="label">04 Real archives</p>
          <h2 id="scans-title" className="h2">
            The same press on real public scans.
          </h2>
          <p className="copy">
            These pages come from the public GovDocs corpus and the Internet
            Archive. Drag the bar under each page to compare the input with the
            file resma wrote.
          </p>
        </div>
        <div className="scans">
          <ScanCompare
            before="/bench/govdocs-orig.webp"
            after="/bench/govdocs-resma.webp"
            width={932}
            height={1213}
            beforeAlt="Original GovDocs journal page with a dark micrograph of graphite fibers"
            afterAlt="The same GovDocs journal page after resma, with the micrograph and text intact"
            file="govdocs-005-005004.pdf"
            page="page 9"
            sizeIn="3.54 MB"
            sizeOut="753 KB"
            saved="-78.75%"
            note="Page 9 shown. Sizes are for the whole file. Page 9 OCR character error delta 0.0019."
          />
          <ScanCompare
            before="/bench/ia-orig.webp"
            after="/bench/ia-resma.webp"
            width={932}
            height={1637}
            beforeAlt="Original 1944 book scan from the Internet Archive with heavy DECLASSIFIED stamps"
            afterAlt="The same 1944 book scan after resma, with stamps and typewritten text intact"
            file="ia-Simplesabotage.pdf"
            page="page 6 of a 1944 book scan"
            sizeIn="2.28 MB"
            sizeOut="774 KB"
            saved="-66.08%"
            note="Page 6 shown. Sizes are for the whole file."
            cohort="All 5 Internet Archive files together, resma saved 27.20% and Hyper Compress saved 26.11%."
          />
          <aside className="font-card">
            <p className="label">Fonts too</p>
            <p className="font-card__nums">
              <span className="font-card__from">9.11%</span>{" "}
              <span aria-hidden="true">to</span>{" "}
              <span className="font-card__to">81.59%</span>
            </p>
            <p className="copy">
              Word files embed the same TrueType font again and again. resma
              merges the copies into one subset. On{" "}
              <code>cc-2023-2023006.pdf</code> savings rose from 9.11% with{" "}
              <code>--no-fonts</code> to 81.59% at SSIM 0.9995.
            </p>
          </aside>
        </div>
      </section>

      <section className="chapter chapter--press" aria-labelledby="ream-title">
        <PressFrame tone="press" />
        <ReamChart>
          <div className="chapter__head chapter__head--press">
            <p className="label">05 The ream</p>
            <h2 id="ream-title" className="h2">
              200 public PDFs. One ream.
            </h2>
            <p className="copy">
              Each ream starts at the full 257.3 MB input and gets pressed to
              the size each engine wrote. Every line in the resma ream is one
              real file from the benchmark, placed by its own byte count.
            </p>
          </div>
        </ReamChart>
        <dl className="proof-strip">
          {PROOF_STATS.map((s) => (
            <div key={s.k}>
              <dt>{s.k}</dt>
              <dd>{s.v}</dd>
            </div>
          ))}
        </dl>
        <p className="press-note">
          resma figures cover 600 runs, three presets on 200 SHA-256 verified
          files. 597 sampled Poppler checks passed across 199 processed files
          and 3 presets. One signed PDF was skipped untouched in all 3 presets.
          Time, SSIM and SSIMULACRA2 medians are for the balanced preset. Apple
          Preview was tested on a 30-file subset. It saved 13.55%, grew 16 of 30
          files, and crashed with SIGSEGV in ImageIO. Hyper Compress saves more
          in total. It is AGPL and has no size target or 3-layer MRC. Across the
          5 Internet Archive files resma saves 27.20% and Hyper Compress saves
          26.11%.{" "}
          <Link href="/engineering/mrc-rdo">Read the method and the CSV.</Link>
        </p>
      </section>

      <section
        className="chapter chapter--paper"
        aria-labelledby="receipt-title"
      >
        <PressFrame />
        <div className="receipt-grid">
          <div className="receipt-grid__copy">
            <p className="label">06 Receipts</p>
            <h2 id="receipt-title" className="h2">
              Every run prints a receipt.
            </h2>
            <p className="copy">
              Each write is atomic and returns JSON with sizes, hashes and
              sampled page scores. Agents read the receipt. CI reads the exit
              code. Pair it with <a href="https://hoja.crafter.run">hoja</a>,
              which reads the page, while resma compresses it and proves the
              result.
            </p>
            <InstallTabs />
            <pre className="cli">
              <code>
                <span className="cli__c">
                  # Hit a 2 MB upload cap and keep the proof
                </span>
                {"\n"}resma compress contract.pdf -o contract-2mb.pdf --target
                2MB --receipt receipt.json
                {"\n\n"}
                <span className="cli__c">
                  # Fail CI if the page count or quality drifts
                </span>
                {"\n"}resma verify contract-2mb.pdf --max-size 2MB --pages 12
                --against contract.pdf --min-ssim 0.95
              </code>
            </pre>
          </div>
          <ReceiptSlip />
        </div>
      </section>

      <section
        id="macos-waitlist"
        className="finale"
        aria-labelledby="finale-title"
      >
        <p className="finale__mark" aria-hidden="true">
          <PlateMark className="finale__glyph" />
          <span>resma</span>
        </p>
        <div className="finale__cta">
          <p className="label">Coming next for macOS</p>
          <h2 id="finale-title" className="finale__title">
            ResmaPDF.app, paid once.
          </h2>
          <p className="copy finale__copy">
            A native window over the same engine. Drop a file, set a size budget
            and compare before and after side by side. $19 at launch, $29 after
            that. The CLI stays free and MIT.
          </p>
          <WaitlistForm source="home" tone="paper" bare />
          <div className="finale__install">
            <InstallLine />
          </div>
        </div>
      </section>
    </div>
  );
}
