export function RegMark({ className }: { className: string }) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" className={className}>
      <circle cx="12" cy="12" r="6" fill="none" stroke="currentColor" />
      <path d="M12 0v24M0 12h24" stroke="currentColor" />
    </svg>
  );
}

export function PressFrame({ tone = "paper" }: { tone?: "paper" | "press" }) {
  return (
    <div className={`press-frame press-frame--${tone}`} aria-hidden="true">
      <div className="press-frame__ruler" />
      <RegMark className="press-frame__reg press-frame__reg--tl" />
      <RegMark className="press-frame__reg press-frame__reg--tr" />
      <RegMark className="press-frame__reg press-frame__reg--bl" />
      <RegMark className="press-frame__reg press-frame__reg--br" />
    </div>
  );
}
