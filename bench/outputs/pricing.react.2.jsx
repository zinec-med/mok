import { useState } from "react";
import { Layers, Check } from "lucide-react";

const nav = ["Product", "Integrations", "Pricing", "Docs"];

const plans = [
  { name: "Starter", price: 0, unit: "per month", desc: "For small teams", cta: "Start with Starter", features: ["1 shared inbox", "500 conversations a month", "Email and live chat"] },
  { name: "Team", price: 24, unit: "per seat / month", desc: "For growing teams", cta: "Start free trial", popular: true, features: ["Unlimited inboxes", "10,000 conversations a month", "Automation rules", "Slack and Jira"] },
  { name: "Business", price: 56, unit: "per seat / month", desc: "For larger organisations", cta: "Talk to sales", features: ["Everything in Team", "Unlimited conversations", "SAML SSO", "Audit log"] },
];

const faqs = [
  ["What happens when my trial ends?", "You move to Starter automatically."],
  ["Can I change plans later?", "Yes, upgrades apply right away."],
  ["What counts as a conversation?", "One thread with one customer."],
  ["How can I pay?", "All major credit cards."],
];

const solid = "bg-indigo-600 text-white hover:bg-indigo-700";
const outline = "border border-indigo-200 text-indigo-700 hover:bg-indigo-50";
const wrap = "mx-auto w-full max-w-6xl px-4 sm:px-6";

export default function Pricing() {
  const [yearly, setYearly] = useState(true);

  return (
    <div className="min-h-screen bg-white font-sans text-slate-900 antialiased">
      <header className="border-b border-slate-100">
        <div className={`${wrap} flex flex-wrap items-center justify-between gap-x-6 gap-y-3 py-3`}>
          <a href="#" className="flex items-center gap-2 text-lg font-bold">
            <span className="grid h-8 w-8 place-items-center rounded-lg bg-indigo-600 text-white">
              <Layers size={18} />
            </span>
            Relaybase
          </a>
          <nav className="order-last flex w-full justify-center gap-6 text-sm text-slate-600 md:order-none md:w-auto">
            {nav.map((n) => (
              <a key={n} href="#" aria-current={n === "Pricing" ? "page" : undefined} className={`${n === "Pricing" ? "font-semibold text-indigo-600" : "hover:text-slate-900"} ${n === "Docs" ? "hidden sm:inline" : ""}`}>
                {n}
              </a>
            ))}
          </nav>
          <div className="flex items-center gap-1 text-sm font-medium sm:gap-2">
            <button className="whitespace-nowrap rounded-lg px-2 py-2 text-slate-700 hover:bg-slate-100 sm:px-3">Sign in</button>
            <button className={`whitespace-nowrap rounded-lg px-3 py-2 ${solid}`}>Book a demo</button>
          </div>
        </div>
      </header>

      <main>
        <section className="bg-gradient-to-b from-indigo-50 to-white">
          <div className={`${wrap} py-12 text-center sm:py-16`}>
            <span className="inline-block rounded-full bg-indigo-100 px-3 py-1 text-xs font-semibold text-indigo-700">14-day free trial on every plan</span>
            <h1 className="mx-auto mt-5 max-w-3xl text-3xl font-bold tracking-tight sm:text-5xl">Pricing that grows with your support team</h1>
            <p className="mt-4 text-slate-600 sm:text-lg">Start free, upgrade when your inbox gets busy.</p>
            <div className="mt-8 flex flex-wrap items-center justify-center gap-3">
              <div className="flex rounded-full bg-slate-100 p-1 text-sm font-medium">
                {["Monthly", "Yearly"].map((label) => {
                  const active = yearly === (label === "Yearly");
                  return (
                    <button key={label} aria-pressed={active} onClick={() => setYearly(label === "Yearly")} className={`rounded-full px-4 py-1.5 ${active ? "bg-white text-indigo-700 shadow" : "text-slate-500"}`}>
                      {label}
                    </button>
                  );
                })}
              </div>
              <span className="rounded-full bg-emerald-100 px-2.5 py-1 text-xs font-semibold text-emerald-700">Save 20%</span>
            </div>
          </div>
        </section>

        <section className={`${wrap} grid gap-6 pb-16 pt-3 md:grid-cols-3`}>
          {plans.map((p) => (
            <article key={p.name} className={`relative flex flex-col rounded-2xl p-6 lg:p-8 ${p.popular ? "border-2 border-indigo-600 shadow-xl shadow-indigo-100" : "border border-slate-200"}`}>
              {p.popular && (
                <span className="absolute -top-3 left-1/2 -translate-x-1/2 whitespace-nowrap rounded-full bg-indigo-600 px-3 py-1 text-xs font-semibold text-white">Most popular</span>
              )}
              <h2 className="text-lg font-semibold">{p.name}</h2>
              <p className="mt-1 text-sm text-slate-500">{p.desc}</p>
              <p className="mt-5 flex flex-wrap items-baseline gap-x-2">
                <span className="text-4xl font-bold">${p.price}</span>
                <span className="text-sm text-slate-500">{p.unit}</span>
              </p>
              <button className={`mt-6 rounded-lg py-2.5 text-sm font-semibold ${p.popular ? solid : outline}`}>{p.cta}</button>
              <ul className="mt-6 space-y-3 text-sm text-slate-700">
                {p.features.map((f) => (
                  <li key={f} className="flex items-start gap-2">
                    <Check size={18} className="shrink-0 text-indigo-600" />
                    {f}
                  </li>
                ))}
              </ul>
            </article>
          ))}
        </section>

        <section className="bg-slate-50 py-14">
          <dl className={`${wrap} grid gap-8 md:grid-cols-2`}>
            {faqs.map(([q, a]) => (
              <div key={q}>
                <dt className="font-semibold">{q}</dt>
                <dd className="mt-2 text-sm text-slate-600">{a}</dd>
              </div>
            ))}
          </dl>
        </section>
      </main>

      <footer className="border-t border-slate-100">
        <div className={`${wrap} flex flex-col items-center justify-between gap-3 py-6 text-sm text-slate-500 sm:flex-row`}>
          <span>© 2026 Relaybase</span>
          <div className="flex gap-5">
            {["Terms", "Privacy", "Status"].map((l) => (
              <a key={l} href="#" className="hover:text-indigo-600">{l}</a>
            ))}
          </div>
        </div>
      </footer>
    </div>
  );
}
