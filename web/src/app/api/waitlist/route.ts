import { NextResponse } from "next/server";

const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

export async function POST(req: Request) {
  try {
    const body = (await req.json()) as { email?: string; source?: string };
    const email = (body.email ?? "").trim().toLowerCase();
    const source = (body.source ?? "web").slice(0, 48);

    if (!EMAIL_RE.test(email) || email.length > 160) {
      return NextResponse.json(
        { ok: false, message: "Please enter a valid email address." },
        { status: 400 },
      );
    }

    const resendKey = process.env.RESEND_API_KEY;
    const audienceId = process.env.RESEND_AUDIENCE_ID;

    if (resendKey && audienceId) {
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
      if (!resp.ok) {
        const text = await resp.text();
        console.error("[resmapdf waitlist] resend error:", resp.status, text);
      }
    } else {
      console.info(
        JSON.stringify({
          event: "resmapdf_waitlist_signup",
          email,
          source,
          at: new Date().toISOString(),
        }),
      );
    }

    return NextResponse.json({
      ok: true,
      message:
        "You are on the ResmaPDF macOS beta list. We will email you as soon as the notarized DMG is ready.",
    });
  } catch {
    return NextResponse.json(
      { ok: false, message: "Invalid request payload." },
      { status: 400 },
    );
  }
}
