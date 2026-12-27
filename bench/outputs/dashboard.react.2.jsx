import { Package, LayoutDashboard, ShoppingBag, Truck, Users, BarChart3, Search, Download, Plus, DollarSign, ClipboardList, Clock, RotateCcw, ArrowRight } from "lucide-react";

const nav = [[LayoutDashboard, "Overview"], [ShoppingBag, "Orders", 24], [Truck, "Shipments"], [Users, "Customers"], [BarChart3, "Reports"]];
const stats = [
  [DollarSign, "Revenue today", "$18,420", "+12% on last Friday", "text-emerald-600"],
  [ClipboardList, "Orders", "312", "+4% on last Friday", "text-emerald-600"],
  [Clock, "Late shipments", "7", "3 more than yesterday", "text-rose-600"],
  [RotateCcw, "Returns", "1.8%", "Same as last week", "text-slate-500"],
];
const days = [["Mon", 210], ["Tue", 248], ["Wed", 232], ["Thu", 291], ["Fri", 312], ["Sat", 188], ["Sun", 142]];
const channels = [["Web shop", 54, "#0f766e"], ["Marketplace", 27, "#2dd4bf"], ["Retail", 19, "#99f6e4"]];
const orders = [
  ["#4821", "Jonas Weber", "Packing", "Today", "$248.00"],
  ["#4820", "Aiko Tanaka", "Shipped", "Today", "$96.50"],
  ["#4819", "Priya Nair", "Address issue", "On hold", "$1,120.00"],
  ["#4818", "Tom Okafor", "Shipped", "Yesterday", "$64.00"],
];
const badge = { Packing: "bg-amber-100 text-amber-800", Shipped: "bg-teal-100 text-teal-800", "Address issue": "bg-rose-100 text-rose-800" };
const card = "rounded-xl border border-slate-200 bg-white p-5";

const Avatar = ({ name, className = "bg-teal-100 text-teal-800" }) => (
  <span className={`flex h-8 w-8 shrink-0 items-center justify-center rounded-full text-xs font-semibold ${className}`}>
    {name.split(" ").map((w) => w[0]).join("")}
  </span>
);

const Button = ({ icon: Icon, children, primary }) => (
  <button className={`flex items-center gap-2 rounded-lg border px-4 py-2 text-sm font-medium ${primary ? "border-teal-700 bg-teal-700 text-white hover:bg-teal-800" : "border-slate-200 bg-white hover:bg-slate-50"}`}>
    <Icon size={16} />{children}
  </button>
);

export default function Dashboard() {
  let offset = 0;
  return (
    <div className="mx-auto flex min-h-screen w-[1440px] bg-slate-50 text-slate-900">
      <aside className="flex w-60 shrink-0 flex-col bg-teal-950 p-4 text-teal-100">
        <div className="mb-8 flex items-center gap-2 px-2 text-lg font-bold text-white">
          <span className="rounded-lg bg-teal-500 p-1.5"><Package size={20} /></span>Parcelwise
        </div>
        <nav className="space-y-1">
          {nav.map(([Icon, label, count]) => (
            <a key={label} href="#" className={`flex items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium ${count ? "bg-teal-800 text-white" : "hover:bg-teal-900"}`}>
              <Icon size={18} />{label}
              {count && <span className="ml-auto rounded-full bg-teal-400 px-2 text-xs font-semibold text-teal-950">{count}</span>}
            </a>
          ))}
        </nav>
        <div className="mt-auto flex items-center gap-3 border-t border-teal-800 px-2 pt-4">
          <Avatar name="Mara Lindqvist" />
          <div>
            <p className="text-sm font-semibold text-white">Mara Lindqvist</p>
            <p className="text-xs text-teal-300">Warehouse lead</p>
          </div>
        </div>
      </aside>

      <main className="flex-1 space-y-6 p-8">
        <header className="flex items-center justify-between">
          <div>
            <h1 className="text-2xl font-bold">Orders</h1>
            <p className="text-sm text-slate-500">24 waiting to be packed before 16:00</p>
          </div>
          <div className="flex gap-3">
            <label className="flex w-64 items-center gap-2 rounded-lg border border-slate-200 bg-white px-3">
              <Search size={16} className="text-slate-400" />
              <input placeholder="Search orders" className="w-full text-sm outline-none" />
            </label>
            <Button icon={Download}>Export</Button>
            <Button icon={Plus} primary>New order</Button>
          </div>
        </header>

        <section className="grid grid-cols-4 gap-4">
          {stats.map(([Icon, label, value, note, tone]) => (
            <div key={label} className={card}>
              <div className="flex items-center justify-between text-sm text-slate-500">
                {label}<span className="rounded-lg bg-teal-50 p-2 text-teal-700"><Icon size={18} /></span>
              </div>
              <p className="mt-2 text-3xl font-bold">{value}</p>
              <p className={`mt-1 text-xs font-medium ${tone}`}>{note}</p>
            </div>
          ))}
        </section>

        <section className="grid grid-cols-3 gap-4">
          <div className={`${card} col-span-2`}>
            <div className="mb-4 flex items-center justify-between">
              <h2 className="font-semibold">Orders per day</h2>
              <div className="flex rounded-lg bg-slate-100 p-1 text-xs font-medium">
                {["Week", "Month", "Year"].map((t, i) => (
                  <button key={t} className={`rounded-md px-3 py-1 ${i ? "text-slate-500" : "bg-white text-teal-800 shadow-sm"}`}>{t}</button>
                ))}
              </div>
            </div>
            <svg viewBox="0 0 700 230" className="w-full">
              {days.map(([d, v], i) => (
                <g key={d} transform={`translate(${i * 100 + 26} 0)`} textAnchor="middle" fontSize="12">
                  <rect y={200 - v * 0.55} width="48" height={v * 0.55} rx="6" fill={d === "Fri" ? "#0f766e" : "#5eead4"} />
                  <text x="24" y={192 - v * 0.55} fill="#334155" fontWeight="600">{v}</text>
                  <text x="24" y="220" fill="#64748b">{d}</text>
                </g>
              ))}
            </svg>
          </div>
          <div className={card}>
            <h2 className="font-semibold">Sales channels</h2>
            <svg viewBox="0 0 42 42" className="mx-auto my-4 h-44 w-44">
              {channels.map(([name, v, color]) => {
                const start = offset;
                offset += v;
                return <circle key={name} cx="21" cy="21" r="15.9155" fill="none" stroke={color} strokeWidth="6" strokeDasharray={`${v} ${100 - v}`} strokeDashoffset={25 - start} />;
              })}
            </svg>
            <ul className="space-y-2 text-sm">
              {channels.map(([name, v, color]) => (
                <li key={name} className="flex items-center gap-2">
                  <span className="h-2.5 w-2.5 rounded-full" style={{ background: color }} />{name}
                  <span className="ml-auto font-semibold">{v}%</span>
                </li>
              ))}
            </ul>
          </div>
        </section>

        <section className={card}>
          <div className="mb-3 flex items-center justify-between">
            <h2 className="font-semibold">Latest orders</h2>
            <a href="#" className="flex items-center gap-1 text-sm font-medium text-teal-700">View all<ArrowRight size={14} /></a>
          </div>
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 text-xs uppercase text-slate-500">
              <tr>{["Order", "Customer", "Status", "Ships", "Total"].map((h) => <th key={h} className="py-2 font-medium last:text-right">{h}</th>)}</tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {orders.map(([id, name, status, ships, total]) => (
                <tr key={id}>
                  <td className="py-3 font-medium">{id}</td>
                  <td><div className="flex items-center gap-3"><Avatar name={name} />{name}</div></td>
                  <td><span className={`rounded-full px-2.5 py-1 text-xs font-medium ${badge[status]}`}>{status}</span></td>
                  <td className="text-slate-500">{ships}</td>
                  <td className="text-right font-semibold">{total}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      </main>
    </div>
  );
}
