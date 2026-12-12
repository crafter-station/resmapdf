const ROWS: [string, string][] = [
  ["ok", "true"],
  ["op", "compress"],
  ["input", "scan-with-photo.pdf"],
  ["input_bytes", "4.75 MB"],
  ["output_bytes", "66.4 KB"],
  ["savings_pct", "98.60"],
  ["worst_page_ssim", "0.9906"],
  ["worst_page_ssimulacra2", "77.93"],
];

export function ReceiptSlip() {
  return (
    <div className="printer">
      <div className="printer__slot" aria-hidden="true" />
      <div className="slip">
        <p className="slip__head">
          <span>resma compress</span> <span>receipt.json</span>
        </p>
        <dl className="slip__rows">
          {ROWS.map(([k, v]) => (
            <div key={k} className="slip__row">
              <dt>{k}</dt>
              <dd>{v}</dd>
            </div>
          ))}
        </dl>
        <p className="slip__foot">
          Abridged. Sizes are rounded for print. The full receipt also carries
          both SHA-256 hashes. Default verification samples up to 6 pages. Pass{" "}
          <code>--verify-all</code> to score every page.
        </p>
      </div>
    </div>
  );
}
