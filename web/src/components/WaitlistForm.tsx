"use client";

import { useState } from "react";

export function WaitlistForm({ source = "home" }: { source?: string }) {
  const [email, setEmail] = useState("");
  const [status, setStatus] = useState<"idle" | "sending" | "done" | "error">(
    "idle",
  );
  const [message, setMessage] = useState("");

  async function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (!email.trim()) return;
    setStatus("sending");
    try {
      const res = await fetch("/api/waitlist", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ email: email.trim(), source }),
      });
      const data = (await res.json()) as { message?: string };
      if (!res.ok) {
        setStatus("error");
        setMessage(data.message ?? "Could not join waitlist.");
        return;
      }
      setStatus("done");
      setMessage(
        data.message ??
          "You are on the macOS beta list. We will email you when the notarized DMG drops.",
      );
      setEmail("");
    } catch {
      setStatus("error");
      setMessage("Network error. Please try again.");
    }
  }

  return (
    <section
      id="macos-waitlist"
      className="rounded-2xl border border-[#27272d] bg-[#161619] p-6 sm:p-8"
    >
      <div className="flex flex-col gap-2 mb-5">
        <p className="text-xs uppercase tracking-wider text-[#f5702e] font-semibold">
          Upcoming Native macOS App
        </p>
        <h2 className="text-xl sm:text-2xl font-semibold text-[#f4f4f5] tracking-tight">
          ResmaPDF for macOS (One-time purchase, $19 launch)
        </h2>
        <p className="text-sm text-[#a1a1aa] max-w-2xl">
          The MIT Rust CLI is free forever. Next up is a thin native SwiftUI
          desktop shell over the exact same engine: drag-and-drop MB budget
          slider, live SSIM before/after split view, Finder Quick Actions, and a
          terminal-to-window approval desk for coding agents.
        </p>
      </div>
      {status === "done" ? (
        <p className="text-sm text-[#34d399] font-medium">{message}</p>
      ) : (
        <form
          onSubmit={onSubmit}
          className="flex flex-col sm:flex-row gap-3 max-w-lg"
        >
          <label htmlFor={`waitlist-${source}`} className="sr-only">
            Email address
          </label>
          <input
            id={`waitlist-${source}`}
            type="email"
            required
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            placeholder="you@domain.com"
            className="flex-1 rounded-lg border border-[#27272d] bg-[#0e0e10] px-3.5 py-2.5 text-sm text-[#f4f4f5] placeholder:text-[#71717a] focus:outline-none focus:border-[#f5702e]"
          />
          <button
            type="submit"
            disabled={status === "sending"}
            className="rounded-lg bg-[#f5702e] px-5 py-2.5 text-sm font-semibold text-[#0e0e10] hover:bg-[#ff8244] transition-colors disabled:opacity-60 cursor-pointer"
          >
            {status === "sending" ? "Joining..." : "Join macOS Beta"}
          </button>
        </form>
      )}
      {status === "error" && (
        <p className="text-xs text-red-400 mt-2">{message}</p>
      )}
      <p className="text-xs text-[#71717a] mt-3">
        No spam. One email when the free notarized beta DMG is ready, plus the
        $19 launch price lock.
      </p>
    </section>
  );
}
