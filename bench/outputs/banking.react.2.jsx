import React from "react";
import { Bell, Send, HandCoins, Plus, MoreHorizontal, ShoppingBasket, Briefcase, TrainFront, Zap, Home, CreditCard, BarChart3, User, ChevronLeft, ChevronRight, PencilLine, Signal, Wifi, BatteryFull, TrendingUp } from "lucide-react";

const card = "rounded-3xl bg-zinc-900";
const actions = [[Send, "Send"], [HandCoins, "Request"], [Plus, "Top up"], [MoreHorizontal, "More"]];
const spend = [["Jan", 820], ["Feb", 940], ["Mar", 760], ["Apr", 1100], ["May", 980], ["Jun", 870]];
const txns = [
  [ShoppingBasket, "Greenmarket", "Groceries", "-$48.20"],
  [Briefcase, "Salary", "Income", "+$3,200.00"],
  [TrainFront, "Metro pass", "Transport", "-$64.00"],
  [Zap, "Lumen Energy", "Bills", "-$82.15"],
];
const tabs = [[Home, "Home"], [CreditCard, "Cards"], [BarChart3, "Stats"], [User, "Profile"]];
const people = [["Ann Lee", "from-rose-400 to-orange-300"], ["Bo Kim", "from-sky-400 to-indigo-500"], ["Cy Diaz", "from-emerald-400 to-teal-600"], ["Di Moss", "from-fuchsia-400 to-purple-600"]];

const Avatar = ({ name, g, size = "h-12 w-12" }) => (
  <div className={`${size} flex shrink-0 items-center justify-center rounded-full bg-gradient-to-br ${g} text-sm font-semibold text-zinc-950`}>
    {name.split(" ").map((w) => w[0]).join("")}
  </div>
);

const Phone = ({ children }) => (
  <div className="flex w-[390px] flex-col overflow-hidden rounded-[44px] border border-zinc-800 bg-zinc-950 text-zinc-100 shadow-2xl">
    <div className="flex items-center justify-between px-7 pb-2 pt-4 text-sm font-semibold">
      <span>9:41</span>
      <div className="flex gap-1.5"><Signal size={16} /><Wifi size={16} /><BatteryFull size={18} /></div>
    </div>
    {children}
  </div>
);

const Chart = () => {
  const pts = spend.map(([, v], i) => [16 + i * 61.6, 100 - ((v - 600) / 600) * 90]);
  const line = pts.map((p, i) => `${i ? "L" : "M"}${p.join(" ")}`).join(" ");
  return (
    <svg viewBox="0 0 340 128" className="mt-2 w-full text-lime-400">
      <defs>
        <linearGradient id="area" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="currentColor" stopOpacity="0.35" />
          <stop offset="1" stopColor="currentColor" stopOpacity="0" />
        </linearGradient>
      </defs>
      <path d={`${line} L324 108 L16 108 Z`} fill="url(#area)" />
      <path d={line} fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinejoin="round" />
      {pts.map(([x, y], i) => (
        <g key={spend[i][0]} textAnchor="middle" fontSize="10">
          <circle cx={x} cy={y} r="3.5" fill="currentColor" />
          <text x={x} y={y - 8} className="fill-zinc-300">{spend[i][1]}</text>
          <text x={x} y="124" className="fill-zinc-500">{spend[i][0]}</text>
        </g>
      ))}
    </svg>
  );
};

const HomeScreen = () => (
  <Phone>
    <div className="flex-1 space-y-5 px-5 pb-5 pt-3">
      <header className="flex items-center gap-3">
        <Avatar name="Elena" g="from-lime-300 to-emerald-500" />
        <div className="flex-1">
          <p className="text-sm text-zinc-400">Good morning,</p>
          <h1 className="text-lg font-semibold">Elena</h1>
        </div>
        <button aria-label="Notifications" className="rounded-full bg-zinc-900 p-3"><Bell size={20} /></button>
      </header>

      <section className="rounded-3xl bg-lime-400 p-5 text-zinc-950">
        <p className="text-sm font-medium opacity-70">Total balance</p>
        <p className="mt-1 text-4xl font-bold tracking-tight">$12,480.50</p>
        <span className="mt-3 inline-flex items-center gap-1 rounded-full bg-zinc-950/10 px-3 py-1 text-xs font-semibold"><TrendingUp size={14} />+2.4% this month</span>
      </section>

      <div className="grid grid-cols-4">
        {actions.map(([Icon, label]) => (
          <button key={label} className="flex flex-col items-center gap-2 text-xs text-zinc-300">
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
        <div className="mb-3 flex items-center justify-between">
          <h2 className="font-semibold">Recent</h2>
          <a href="#" className="text-sm font-medium text-lime-400">See all</a>
        </div>
        <ul className="space-y-3">
          {txns.map(([Icon, name, cat, amt]) => (
            <li key={name} className="flex items-center gap-3">
              <span className="flex h-11 w-11 items-center justify-center rounded-full bg-zinc-900"><Icon size={19} /></span>
              <div className="flex-1">
                <p className="text-sm font-medium">{name}</p>
                <p className="text-xs text-zinc-500">{cat}</p>
              </div>
              <span className={`text-sm font-semibold tabular-nums ${amt[0] === "+" ? "text-lime-400" : ""}`}>{amt}</span>
            </li>
          ))}
        </ul>
      </section>
    </div>
    <nav className="grid grid-cols-4 border-t border-zinc-800 pb-6 pt-3">
      {tabs.map(([Icon, label], i) => (
        <button key={label} className={`flex flex-col items-center gap-1 text-xs ${i ? "text-zinc-500" : "text-lime-400"}`}>
          <Icon size={22} />{label}
        </button>
      ))}
    </nav>
  </Phone>
);

const SendScreen = () => (
  <Phone>
    <div className="flex flex-1 flex-col gap-5 px-5 pb-8 pt-3">
      <header className="relative flex items-center justify-center">
        <button aria-label="Back" className="absolute left-0 rounded-full bg-zinc-900 p-2.5"><ChevronLeft size={20} /></button>
        <h1 className="py-2 text-lg font-semibold">Send money</h1>
      </header>

      <div className="grid grid-cols-4">
        {people.map(([name, g], i) => (
          <button key={name} className="flex flex-col items-center gap-2 text-xs text-zinc-300">
            <span className={`rounded-full border-2 p-0.5 ${i ? "border-transparent" : "border-lime-400"}`}><Avatar name={name} g={g} size="h-14 w-14" /></span>
            {name}
          </button>
        ))}
      </div>

      <div className={`${card} flex items-center gap-3 p-4`}>
        <Avatar name={people[0][0]} g={people[0][1]} />
        <div className="flex-1">
          <p className="font-medium">Ann Lee</p>
          <p className="text-sm text-zinc-500">Checking ··4821</p>
        </div>
        <button className="flex items-center text-sm font-medium text-lime-400">Change<ChevronRight size={16} /></button>
      </div>

      <div className="py-6 text-center">
        <p className="text-6xl font-bold tracking-tight">$250<span className="text-zinc-500">.00</span></p>
        <p className="mt-3 text-sm text-zinc-400">Available $12,480.50</p>
      </div>

      <label className={`${card} flex items-center gap-3 px-4 py-4`}>
        <PencilLine size={18} className="text-zinc-500" />
        <input placeholder="Add a note" className="w-full bg-transparent text-sm outline-none placeholder:text-zinc-500" />
      </label>

      <dl className={`${card} divide-y divide-zinc-800 px-4 text-sm`}>
        {[["Fee", "Free"], ["Arrives", "Today"]].map(([k, v]) => (
          <div key={k} className="flex justify-between py-4">
            <dt className="text-zinc-400">{k}</dt>
            <dd className="font-medium">{v}</dd>
          </div>
        ))}
      </dl>

      <button className="mt-auto w-full rounded-full bg-lime-400 py-4 font-semibold text-zinc-950">Send $250.00</button>
    </div>
  </Phone>
);

export default function BankingMock() {
  return (
    <main className="flex min-h-screen flex-wrap items-stretch justify-center gap-10 bg-black p-10 font-sans">
      <HomeScreen />
      <SendScreen />
    </main>
  );
}
