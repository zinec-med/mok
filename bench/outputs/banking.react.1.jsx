import { useState } from "react";
import { Bell, Send, HandCoins, Plus, MoreHorizontal, ShoppingBasket, Briefcase, TrainFront, Zap, Home, CreditCard, BarChart3, User, ChevronLeft, ArrowUpRight, Signal, Wifi, BatteryFull, Pencil } from "lucide-react";

const actions = [[Send, "Send"], [HandCoins, "Request"], [Plus, "Top up"], [MoreHorizontal, "More"]];
const txns = [
  [ShoppingBasket, "Greenmarket", "Groceries", "-$48.20"],
  [Briefcase, "Salary", "Income", "+$3,200.00"],
  [TrainFront, "Metro pass", "Transport", "-$64.00"],
  [Zap, "Lumen Energy", "Bills", "-$82.15"],
];
const tabs = [[Home, "Home"], [CreditCard, "Cards"], [BarChart3, "Stats"], [User, "Profile"]];
const spend = [["Jan", 820], ["Feb", 940], ["Mar", 760], ["Apr", 1100], ["May", 980], ["Jun", 870]];
const people = [["Ann Lee", "from-rose-400 to-orange-300"], ["Bo Kim", "from-sky-400 to-indigo-500"], ["Cy Diaz", "from-emerald-400 to-teal-600"], ["Di Moss", "from-fuchsia-400 to-purple-600"]];
const card = "rounded-3xl bg-zinc-900";

const Avatar = ({ name, tone, size = "h-11 w-11" }) => (
  <div className={`${size} ${tone} flex shrink-0 items-center justify-center rounded-full bg-gradient-to-br text-sm font-semibold text-zinc-950`}>
    {name.split(" ").map((w) => w[0]).join("")}
  </div>
);

const Phone = ({ children }) => (
  <div className="flex min-h-[844px] w-[390px] shrink-0 flex-col overflow-hidden rounded-[44px] border border-zinc-800 bg-zinc-950 text-zinc-100 shadow-2xl">
    <div className="flex items-center justify-between px-7 pt-4 pb-2 text-sm font-semibold">
      <span>9:41</span>
      <div className="flex gap-1.5"><Signal size={16} /><Wifi size={16} /><BatteryFull size={18} /></div>
    </div>
    {children}
  </div>
);

function Chart() {
  const pts = spend.map(([, v], i) => [20 + i * 60, 110 - ((v - 600) / 600) * 100]);
  const line = pts.map(([x, y], i) => `${i ? "L" : "M"}${x} ${y}`).join(" ");
  return (
    <svg viewBox="0 0 340 134" className="mt-2 w-full">
      <defs>
        <linearGradient id="area" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#a3e635" stopOpacity="0.45" />
          <stop offset="1" stopColor="#a3e635" stopOpacity="0" />
        </linearGradient>
      </defs>
      <path d={`${line} L320 114 L20 114 Z`} fill="url(#area)" />
      <path d={line} fill="none" stroke="#a3e635" strokeWidth="2.5" strokeLinejoin="round" />
      {pts.map(([x, y], i) => (
        <g key={i} textAnchor="middle" fontSize="10">
          <circle cx={x} cy={y} r="3" fill="#a3e635" />
          <text x={x} y={y - 8} fill="#e4e4e7">{spend[i][1]}</text>
          <text x={x} y="130" fill="#71717a">{spend[i][0]}</text>
        </g>
      ))}
    </svg>
  );
}

function HomeScreen({ onSend }) {
  return (
    <Phone>
      <div className="flex-1 space-y-4 px-5 pt-3 pb-4">
        <header className="flex items-center gap-3">
          <Avatar name="Elena" tone="from-lime-300 to-emerald-500" />
          <h1 className="flex-1 text-lg font-semibold">Good morning, Elena</h1>
          <button aria-label="Notifications" className="rounded-full bg-zinc-900 p-2.5"><Bell size={20} /></button>
        </header>
        <section className="rounded-3xl bg-lime-400 p-5 text-zinc-950">
          <p className="text-sm font-medium opacity-70">Total balance</p>
          <p className="mt-1 text-4xl font-bold tracking-tight">$12,480.50</p>
          <p className="mt-3 inline-flex items-center gap-1 rounded-full bg-zinc-950/10 px-2.5 py-1 text-xs font-semibold"><ArrowUpRight size={14} />+2.4% this month</p>
        </section>
        <div className="grid grid-cols-4 text-center text-xs text-zinc-300">
          {actions.map(([Icon, label]) => (
            <button key={label} onClick={label === "Send" ? onSend : undefined} className="flex flex-col items-center gap-2">
              <span className="flex h-14 w-14 items-center justify-center rounded-full bg-zinc-900 text-lime-400"><Icon size={22} /></span>
              {label}
            </button>
          ))}
        </div>
        <section className={`${card} p-4`}>
          <h2 className="font-semibold">Spending</h2>
          <Chart />
        </section>
        <section>
          <div className="mb-2 flex items-center justify-between">
            <h2 className="font-semibold">Recent</h2>
            <a href="#" className="text-sm text-lime-400">See all</a>
          </div>
          {txns.map(([Icon, name, cat, amt]) => (
            <div key={name} className="flex items-center gap-3 py-2">
              <span className="flex h-11 w-11 items-center justify-center rounded-full bg-zinc-900"><Icon size={19} /></span>
              <div className="flex-1">
                <p className="text-sm font-medium">{name}</p>
                <p className="text-xs text-zinc-500">{cat}</p>
              </div>
              <span className={`text-sm font-semibold ${amt[0] === "+" ? "text-lime-400" : ""}`}>{amt}</span>
            </div>
          ))}
        </section>
      </div>
      <nav className="grid grid-cols-4 border-t border-zinc-800 pt-3 pb-6 text-[11px]">
        {tabs.map(([Icon, label], i) => (
          <button key={label} className={`flex flex-col items-center gap-1 ${i ? "text-zinc-500" : "text-lime-400"}`}><Icon size={22} />{label}</button>
        ))}
      </nav>
    </Phone>
  );
}

function SendScreen({ onBack }) {
  const [selected, setSelected] = useState("Ann Lee");
  return (
    <Phone>
      <div className="flex flex-1 flex-col px-5 pt-3 pb-8">
        <header className="flex items-center">
          <button aria-label="Back" onClick={onBack} className="rounded-full bg-zinc-900 p-2.5"><ChevronLeft size={20} /></button>
          <h1 className="flex-1 pr-10 text-center text-lg font-semibold">Send money</h1>
        </header>
        <div className="mt-6 grid grid-cols-4">
          {people.map(([name, tone]) => (
            <button key={name} onClick={() => setSelected(name)} className="flex flex-col items-center gap-2 text-xs">
              <span className={`rounded-full border-2 p-0.5 ${selected === name ? "border-lime-400" : "border-transparent"}`}><Avatar name={name} tone={tone} size="h-14 w-14" /></span>
              {name}
            </button>
          ))}
        </div>
        <div className={`${card} mt-6 flex items-center gap-3 p-4`}>
          <Avatar name={selected} tone={people.find(([n]) => n === selected)[1]} />
          <div className="flex-1">
            <p className="text-sm font-semibold">{selected}</p>
            <p className="text-xs text-zinc-500">Checking ··4821</p>
          </div>
          <button className="text-sm font-medium text-lime-400">Change</button>
        </div>
        <div className="py-12 text-center">
          <p className="text-6xl font-bold tracking-tight">$250.00</p>
          <p className="mt-3 text-sm text-zinc-500">Available $12,480.50</p>
        </div>
        <label className={`${card} flex items-center gap-3 px-4 py-4 text-zinc-500`}>
          <Pencil size={18} />
          <input placeholder="Add a note" className="flex-1 bg-transparent text-sm text-zinc-100 outline-none placeholder:text-zinc-500" />
        </label>
        <dl className={`${card} mt-3 divide-y divide-zinc-800 px-4 text-sm`}>
          {[["Fee", "Free"], ["Arrives", "Today"]].map(([k, v]) => (
            <div key={k} className="flex justify-between py-3.5"><dt className="text-zinc-500">{k}</dt><dd className="font-medium">{v}</dd></div>
          ))}
        </dl>
        <button className="mt-auto w-full rounded-full bg-lime-400 py-4 font-semibold text-zinc-950">Send $250.00</button>
      </div>
    </Phone>
  );
}

export default function BankingMock() {
  const focus = (id) => document.getElementById(id)?.scrollIntoView({ behavior: "smooth", inline: "center" });
  return (
    <main className="flex min-h-screen flex-wrap items-start justify-center gap-10 bg-black p-10 font-sans">
      <div id="home"><HomeScreen onSend={() => focus("send")} /></div>
      <div id="send"><SendScreen onBack={() => focus("home")} /></div>
    </main>
  );
}
