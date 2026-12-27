import { useState } from "react";
import { Settings, Users, CreditCard, Shield, Plug, Compass, UserPlus, Search, ChevronDown } from "lucide-react";

const nav = [
  [Settings, "General"],
  [Users, "Members"],
  [CreditCard, "Billing", 1],
  [Shield, "Security"],
  [Plug, "Integrations"],
];

const members = [
  ["Maya Torres", "maya@northlane.io", "Owner", "Now", "Active", "from-blue-400 to-indigo-600"],
  ["Leo Park", "leo@northlane.io", "Admin", "2 hours ago", "Active", "from-sky-300 to-blue-600"],
  ["Ana Ruiz", "ana@northlane.io", "Editor", "Yesterday", "Active", "from-violet-400 to-blue-500"],
  ["Sam Obi", "sam@northlane.io", "Viewer", "3 weeks ago", "Inactive", "from-slate-300 to-slate-500"],
];

const input = "w-full rounded-lg border border-slate-200 bg-white px-3 py-2 text-sm outline-none focus:border-blue-500 focus:ring-2 focus:ring-blue-100";
const card = "rounded-xl border border-slate-200 bg-white shadow-sm";

const Select = ({ options, className = "", ...props }) => (
  <div className={`relative ${className}`}>
    <select className={`${input} appearance-none pr-9`} {...props}>
      {options.map(([value, label = value]) => <option key={value} value={value}>{label}</option>)}
    </select>
    <ChevronDown size={16} className="pointer-events-none absolute right-3 top-1/2 -translate-y-1/2 text-slate-400" />
  </div>
);

const Toggle = ({ label, on, onClick }) => (
  <div className="flex items-center justify-between py-3">
    <span className="text-sm font-medium">{label}</span>
    <button role="switch" aria-checked={on} aria-label={label} onClick={onClick} className={`h-6 w-11 rounded-full p-0.5 transition ${on ? "bg-blue-600" : "bg-slate-300"}`}>
      <span className={`block h-5 w-5 rounded-full bg-white shadow transition ${on ? "translate-x-5" : ""}`} />
    </button>
  </div>
);

const initial = { role: "Editor", domain: "northlane.io", twoFactor: true, invites: false };

export default function MembersSettings() {
  const [tab, setTab] = useState("Active");
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState("All");
  const [saved, setSaved] = useState(initial);
  const [form, setForm] = useState(initial);
  const set = (key, value) => setForm({ ...form, [key]: value });

  const rows = tab === "Active"
    ? members.filter(([name, email, role]) => `${name} ${email}`.toLowerCase().includes(query.toLowerCase()) && (filter === "All" || role === filter))
    : [];

  return (
    <div className="mx-auto flex min-h-screen w-[1280px] bg-slate-50 text-slate-900">
      <aside className="w-60 shrink-0 border-r border-slate-200 bg-white p-4">
        <div className="mb-8 flex items-center gap-2 px-2 text-lg font-bold">
          <span className="rounded-lg bg-blue-600 p-1.5 text-white"><Compass size={18} /></span>
          Northlane
        </div>
        <nav className="space-y-1">
          {nav.map(([Icon, label, badge]) => (
            <a key={label} href="#" className={`flex items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium ${label === "Members" ? "bg-blue-50 text-blue-700" : "text-slate-600 hover:bg-slate-100"}`}>
              <Icon size={18} />
              {label}
              {badge && <span className="ml-auto rounded-full bg-blue-600 px-2 text-xs leading-5 text-white">{badge}</span>}
            </a>
          ))}
        </nav>
      </aside>

      <main className="flex-1 space-y-6 p-10">
        <header className="flex items-start justify-between">
          <div>
            <h1 className="text-2xl font-bold">Members</h1>
            <p className="mt-1 text-sm text-slate-500">8 of 10 seats used</p>
            <div role="progressbar" aria-valuenow={80} aria-valuemin={0} aria-valuemax={100} className="mt-3 h-2 w-64 rounded-full bg-blue-100">
              <div className="h-full w-4/5 rounded-full bg-blue-600" />
            </div>
          </div>
          <button className="flex items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-sm font-semibold text-white hover:bg-blue-700">
            <UserPlus size={16} /> Invite people
          </button>
        </header>

        <section>
          <div className="flex gap-6 border-b border-slate-200">
            {["Active", "Pending", "Deactivated"].map((t) => (
              <button key={t} onClick={() => setTab(t)} className={`-mb-px border-b-2 pb-3 text-sm font-medium ${tab === t ? "border-blue-600 text-blue-700" : "border-transparent text-slate-500"}`}>{t}</button>
            ))}
          </div>

          <div className="my-4 flex justify-between">
            <div className="relative w-80">
              <Search size={16} className="absolute left-3 top-1/2 -translate-y-1/2 text-slate-400" />
              <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Search by name or email" className={`${input} pl-9`} />
            </div>
            <Select className="w-44" aria-label="Role" value={filter} onChange={(e) => setFilter(e.target.value)} options={[["All", "Role: All roles"], ["Owner"], ["Admin"], ["Editor"], ["Viewer"]]} />
          </div>

          <div className={`${card} overflow-hidden`}>
            <table className="w-full text-left text-sm">
              <thead className="bg-slate-50 text-xs uppercase tracking-wide text-slate-500">
                <tr>{["Name", "Role", "Last active", "Status"].map((h) => <th key={h} className="px-5 py-3 font-medium">{h}</th>)}</tr>
              </thead>
              <tbody className="divide-y divide-slate-100">
                {rows.map(([name, email, role, last, status, gradient]) => (
                  <tr key={email} className="hover:bg-blue-50/40">
                    <td className="px-5 py-3">
                      <div className="flex items-center gap-3">
                        <span className={`flex h-9 w-9 items-center justify-center rounded-full bg-gradient-to-br text-xs font-semibold text-white ${gradient}`}>{name.split(" ").map((w) => w[0]).join("")}</span>
                        <div>
                          <div className="font-medium">{name}</div>
                          <div className="text-slate-500">{email}</div>
                        </div>
                      </div>
                    </td>
                    <td className="px-5 py-3">{role}</td>
                    <td className="px-5 py-3 text-slate-500">{last}</td>
                    <td className="px-5 py-3">
                      <span className={`rounded-full px-2.5 py-1 text-xs font-medium ${status === "Active" ? "bg-emerald-50 text-emerald-700" : "bg-slate-100 text-slate-600"}`}>{status}</span>
                    </td>
                  </tr>
                ))}
                {!rows.length && <tr><td colSpan={4} className="px-5 py-10 text-center text-slate-500">No members to show</td></tr>}
              </tbody>
            </table>
          </div>
        </section>

        <section className={`${card} p-6`}>
          <h2 className="mb-4 font-semibold">Defaults for new members</h2>
          <div className="grid grid-cols-2 gap-4">
            <label className="space-y-1.5 text-sm font-medium">
              <span>Default role</span>
              <Select value={form.role} onChange={(e) => set("role", e.target.value)} options={[["Admin"], ["Editor"], ["Viewer"]]} />
            </label>
            <label className="space-y-1.5 text-sm font-medium">
              <span>Allowed email domain</span>
              <input value={form.domain} onChange={(e) => set("domain", e.target.value)} className={`${input} font-normal`} />
            </label>
          </div>
          <div className="mt-3 divide-y divide-slate-100">
            <Toggle label="Require two-factor login" on={form.twoFactor} onClick={() => set("twoFactor", !form.twoFactor)} />
            <Toggle label="Let members invite others" on={form.invites} onClick={() => set("invites", !form.invites)} />
          </div>
          <div className="mt-4 flex justify-end gap-3">
            <button onClick={() => setForm(saved)} className="rounded-lg border border-slate-200 px-4 py-2 text-sm font-medium hover:bg-slate-50">Cancel</button>
            <button onClick={() => setSaved(form)} className="rounded-lg bg-blue-600 px-4 py-2 text-sm font-semibold text-white hover:bg-blue-700">Save changes</button>
          </div>
        </section>
      </main>
    </div>
  );
}
