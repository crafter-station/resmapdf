export function PlateMark({ className }: { className?: string }) {
  return (
    <svg
      viewBox="0 0 24 24"
      aria-hidden="true"
      focusable="false"
      className={className}
    >
      <rect width="24" height="24" fill="#141414" />
      <rect x="4" y="15" width="16" height="3" fill="#5c5c63" />
      <rect x="4" y="10.5" width="16" height="3" fill="#9e9ea6" />
      <rect x="4" y="6" width="12.5" height="3" fill="#f5f5f2" />
      <rect x="17.2" y="6" width="2.8" height="3" fill="#f5702e" />
    </svg>
  );
}
