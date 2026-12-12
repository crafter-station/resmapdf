import { NextResponse } from "next/server";

const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

export async function POST(req: Request) {
  try {
    const body = (await req.json()) as { email?: string; source?: string };
    const email = (body.email ?? "").trim().toLowerCase();

    if (!EMAIL_RE.test(email) || email.length > 160) {
      return NextResponse.json(
        { ok: false, message: "Please enter a valid email address." },
        { status: 400 },
      );
    }

    const resendKey = process.env.RESEND_API_KEY;
    const audienceId = process.env.RESEND_AUDIENCE_ID;

    if (!resendKey || !audienceId) {
      return NextResponse.json(
        {
          ok: false,
          code: "waitlist_unconfigured",
          message:
            "Waitlist signups are not connected yet. Watch github.com/crafter-station/resmapdf/releases for the macOS beta DMG.",
        },
        { status: 503 },
      );
    }

    const resp = await fetch(
      `https://api.resend.com/audiences/${audienceId}/contacts`,
      {
        method: "POST",
        headers: {
          Authorization: `Bearer ${resendKey}`,
          "Content-Type": "application/json",
        },
        body: JSON.stringify({
          email,
          unsubscribed: false,
        }),
      },
    );

    if (resp.status === 409) {
      const bodyText = (await resp.text()).toLowerCase();
      if (bodyText.includes("already") || bodyText.includes("exists")) {
        return NextResponse.json({
          ok: true,
          message: "That email is already on the ResmaPDF macOS beta list.",
        });
      }
      console.error("[resmapdf waitlist] unexpected 409:", bodyText);
      return NextResponse.json(
        {
          ok: false,
          code: "waitlist_upstream_conflict",
          message:
            "Could not save your email right now. Please try again in a moment.",
        },
        { status: 502 },
      );
    }

    if (!resp.ok) {
      const text = await resp.text();
      console.error("[resmapdf waitlist] resend error:", resp.status, text);
      return NextResponse.json(
        {
          ok: false,
          code: "waitlist_upstream_error",
          message:
            "Could not save your email right now. Please try again in a moment.",
        },
        { status: 502 },
      );
    }

    return NextResponse.json({
      ok: true,
      message:
        "You are on the ResmaPDF macOS beta list. We will email you when the notarized DMG drops.",
    });
  } catch {
    return NextResponse.json(
      { ok: false, message: "Invalid request payload." },
      { status: 400 },
    );
  }
}
