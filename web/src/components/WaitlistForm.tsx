"use client";

import { useState } from "react";

type Tone = "press" | "paper";

export function WaitlistForm({
  source = "home",
  tone = "press",
  bare = false,
}: {
  source?: string;
  tone?: Tone;
  bare?: boolean;
}) {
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
      let data: { message?: string; ok?: boolean } = {};
      try {
        data = (await res.json()) as { message?: string; ok?: boolean };
      } catch {
        data = {};
      }
      if (!res.ok || data.ok !== true) {
        setStatus("error");
        setMessage(
          data.message ??
            `The waitlist is unavailable right now (HTTP ${res.status}). Your email was not saved. Please try again later.`,
        );
        return;
      }
      setStatus("done");
      setMessage(
        data.message ??
          "You are on the list. We will email you once when the notarized beta is ready.",
      );
      setEmail("");
    } catch {
      setStatus("error");
      setMessage("Network error. Your email was not saved. Please try again.");
    }
  }

  const form = (
    <>
      {status === "done" ? (
        <output className="waitlist__done">{message}</output>
      ) : (
        <form onSubmit={onSubmit} className="waitlist__form">
          <label htmlFor={`waitlist-${source}`} className="sr-only">
            Email address
          </label>
          <input
            id={`waitlist-${source}`}
            type="email"
            required
            autoComplete="email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            placeholder="you@domain.com"
            className="waitlist__input"
          />
          <button
            type="submit"
            disabled={status === "sending"}
            className="waitlist__btn"
          >
            {status === "sending" ? "Joining..." : "Join the macOS waitlist"}
          </button>
        </form>
      )}
      {status === "error" && (
        <p className="waitlist__error" role="alert">
          {message}
        </p>
      )}
      <p className="waitlist__fine">
        One email when the notarized beta is ready, with the $19 launch price
        held for you.
      </p>
    </>
  );

  if (bare) {
    return <div className={`waitlist waitlist--${tone}`}>{form}</div>;
  }

  return (
    <section id="macos-waitlist" className={`waitlist waitlist--${tone}`}>
      <p className="waitlist__kicker">Coming next for macOS</p>
      <h2 className="waitlist__title">ResmaPDF.app, one payment</h2>
      <p className="waitlist__body">
        The MIT CLI stays free. ResmaPDF.app is a native window over the same
        engine. Drop a file, set a size budget, and compare before and after
        side by side. It costs $19 at launch and $29 after that, paid once.
      </p>
      {form}
    </section>
  );
}
