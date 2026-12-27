import { Package, LayoutDashboard, ShoppingBag, Truck, Users, BarChart3, Search, Download, Plus, DollarSign, Clock, RotateCcw, ArrowRight } from "lucide-react";

const nav = [["Overview", LayoutDashboard], ["Orders", ShoppingBag, 24], ["Shipments", Truck], ["Customers", Users], ["Reports", BarChart3]];
const stats = [
  ["Revenue today", "$18,420", "+12% on last Friday", DollarSign, "text-emerald-600"],
  ["Orders", "312", "+4% on last Friday", ShoppingBag, "text-emerald-600"],
  ["Late shipments", "7", "3 more than yesterday", Clock, "text-rose-600"],
  ["Returns", "1.8%", "Same as last week", RotateCcw, "text-slate-500"],
];
const days = [["Mon", 210], ["Tue", 248], ["Wed", 232], ["Thu", 291], ["Fri", 312], ["Sat", 188], ["Sun", 142]];
const channels = [["Web shop", 54, "#0f766e"], ["Marketplace", 27, "#2dd4bf"], ["Retail", 19, "#99f6e4"]];
const orders = [
  ["#4821", "Jonas Weber", "Packing", "Today", "$248.00"],
  ["#4820", "Aiko Tanaka", "Shipped", "Today", "$96.50"],
  ["#4819", "Priya Nair", "Address issue", "On hold", "$1,120.00"],
  ["#4818", "Tom Okafor", "Shipped", "Yesterday", "$64.00"],
];
const badge = { Packing: "bg-amber-50 text-amber-700", Shipped: "bg-teal-50 text-teal-700", "Address issue": "bg-rose-50 text-rose-700" };
const card = "rounded-xl border border-slate-200 bg-white p-5";
const btn = "flex items-center gap-2 rounded-lg px-4 py-2 text-sm font-medium";

const Avatar = ({ name, className = "bg-teal-100 text-teal-800" }) => (
  <span className={`flex h-8 w-8 shrink-0 items-center justify-center rounded-full text-xs font-semibold ${className}`}>
    {name.split(" ").map((w) => w[0]).join("")}
  </span>
);

function BarChart() {
  return (
    <svg viewBox="0 0 640 240" className="mt-4 w-full">
      {[0, 100, 200, 300].map((v) => (
        <g key={v}>
          <line x1="36" x2="640" y1={210 - v * 0.6} y2={210 - v * 0.6} stroke="#e2e8f0" />
          <text x="0" y={214 - v * 0.6} className="fill-slate-400 text-xs">{v}</text>
        </g>
      ))}
      {days.map(([d, v], i) => {
        const x = 56 + i * 85, y = 210 - v * 0.6;
        return (
          <g key={d} className="text-xs" textAnchor="middle">
            <rect x={x} y={y} width="44" height={v * 0.6} rx="4" fill={d === "Fri" ? "#0f766e" : "#5eead4"} />
            <text x={x + 22} y={y - 6} className="fill-slate-700 font-medium">{v}</text>
            <text x={x + 22} y="232" className="fill-slate-500">{d}</text>
          </g>
        );
      })}
    </svg>
  );
}

function Donut() {
  let offset = 0;
  return (
    <div className={card}>
      <h2 className="font-semibold">Sales channels</h2>
      <svg viewBox="0 0 42 42" className="mx-auto my-5 h-44 w-44">
        {channels.map(([n, v, c]) => {
          const start = offset;
          offset += v;
          return <circle key={n} cx="21" cy="21" r="15.915" fill="none" stroke={c} strokeWidth="6" strokeDasharray={`${v} ${100 - v}`} strokeDashoffset={25 - start} />;
        })}
      </svg>
      <ul className="space-y-2 text-sm">
        {channels.map(([n, v, c]) => (
          <li key={n} className="flex items-center gap-2">
            <span className="h-2.5 w-2.5 rounded-full" style={{ background: c }} />
            <span className="text-slate-600">{n}</span>
            <span className="ml-auto font-medium">{v}%</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

export default function Dashboard() {
  return (
    <div className="flex min-h-screen w-[1440px] bg-slate-50 text-slate-900">
      <aside className="flex w-60 shrink-0 flex-col bg-teal-950 p-4 text-teal-100">
        <div className="mb-8 flex items-center gap-2 px-2 text-lg font-semibold text-white">
          <span className="rounded-lg bg-teal-500 p-1.5"><Package size={18} /></span>Parcelwise
        </div>
        <nav className="space-y-1">
          {nav.map(([label, Icon, count]) => (
            <a key={label} className={`flex items-center gap-3 rounded-lg px-3 py-2 text-sm ${count ? "bg-teal-800 font-medium text-white" : "hover:bg-teal-900"}`}>
              <Icon size={18} />{label}
              {count && <span className="ml-auto rounded-full bg-teal-400 px-2 text-xs font-semibold text-teal-950">{count}</span>}
            </a>
          ))}
        </nav>
        <div className="mt-auto flex items-center gap-3 border-t border-teal-800 px-2 pt-4">
          <Avatar name="Mara Lindqvist" />
          <div>
            <p className="text-sm font-medium text-white">Mara Lindqvist</p>
            <p className="text-xs text-teal-300">Warehouse lead</p>
          </div>
        </div>
      </aside>

      <main className="flex-1 space-y-6 p-8">
        <header className="flex items-center gap-3">
          <div className="mr-auto">
            <h1 className="text-2xl font-semibold">Orders</h1>
            <p className="text-sm text-slate-500">24 waiting to be packed before 16:00</p>
          </div>
          <label className="flex w-64 items-center gap-2 rounded-lg border border-slate-200 bg-white px-3 py-2 text-sm text-slate-400">
            <Search size={16} />
            <input placeholder="Search orders" className="w-full bg-transparent outline-none" />
          </label>
          <button className={`${btn} border border-slate-200 bg-white`}><Download size={16} />Export</button>
          <button className={`${btn} bg-teal-700 text-white`}><Plus size={16} />New order</button>
        </header>

        <section className="grid grid-cols-4 gap-4">
          {stats.map(([label, value, note, Icon, tone]) => (
            <div key={label} className={card}>
              <div className="flex items-center justify-between text-sm text-slate-500">
                {label}<span className="rounded-lg bg-teal-50 p-2 text-teal-700"><Icon size={18} /></span>
              </div>
              <p className="mt-1 text-2xl font-semibold">{value}</p>
              <p className={`mt-1 text-xs ${tone}`}>{note}</p>
            </div>
          ))}
        </section>

        <section className="grid grid-cols-3 gap-4">
          <div className={`${card} col-span-2`}>
            <div className="flex items-center justify-between">
              <h2 className="font-semibold">Orders per day</h2>
              <div className="flex rounded-lg bg-slate-100 p-1 text-xs font-medium">
                {["Week", "Month", "Year"].map((t, i) => (
                  <button key={t} className={`rounded-md px-3 py-1 ${i ? "text-slate-500" : "bg-white text-teal-800 shadow-sm"}`}>{t}</button>
                ))}
              </div>
            </div>
            <BarChart />
          </div>
          <Donut />
        </section>

        <section className={card}>
          <div className="mb-3 flex items-center justify-between">
            <h2 className="font-semibold">Latest orders</h2>
            <a className="flex items-center gap-1 text-sm font-medium text-teal-700">View all<ArrowRight size={14} /></a>
          </div>
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 text-xs uppercase text-slate-400">
              <tr>{["Order", "Customer", "Status", "Ships", "Total"].map((h) => <th key={h} className="py-2 font-medium last:text-right">{h}</th>)}</tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {orders.map(([id, name, status, ships, total]) => (
                <tr key={id}>
                  <td className="py-3 font-medium">{id}</td>
                  <td><div className="flex items-center gap-3"><Avatar name={name} />{name}</div></td>
                  <td><span className={`rounded-full px-2.5 py-1 text-xs font-medium ${badge[status]}`}>{status}</span></td>
                  <td className="text-slate-500">{ships}</td>
                  <td className="text-right font-medium tabular-nums">{total}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      </main>
    </div>
  );
}
