import { useState } from "react";
import { MapPin, Search, Star, Plus, Minus, Home, Compass, ShoppingBasket, User, ArrowLeft, Heart, Flame, Clock, Check, Signal, Wifi, BatteryFull } from "lucide-react";

const dishes = [
  { name: "Roast squash soup", farm: "Hillcrest Farm", time: "25 min", rating: "4.9", reviews: 212, bg: "from-amber-300 via-orange-400 to-orange-700" },
  { name: "Tomato galette", farm: "Three Oaks", time: "35 min", rating: "4.7", reviews: 98, bg: "from-yellow-300 via-red-400 to-red-700" },
  { name: "Buttermilk loaf", farm: "Mill Road Bakery", time: "20 min", rating: "4.8", reviews: 340, bg: "from-yellow-100 via-amber-300 to-amber-700" },
];
const tabs = [["Home", Home], ["Browse", Compass], ["Basket", ShoppingBasket], ["You", User]];

const Phone = ({ id, children }) => (
  <section id={id} className="flex h-[844px] w-[390px] shrink-0 scroll-m-6 flex-col overflow-hidden rounded-[44px] border-8 border-stone-900 bg-orange-50 text-stone-900 shadow-2xl">
    {children}
  </section>
);

const StatusBar = () => (
  <div className="flex items-center justify-between px-6 py-3 text-sm font-semibold">
    <span>9:41</span>
    <span className="flex gap-1.5"><Signal size={16} /><Wifi size={16} /><BatteryFull size={18} /></span>
  </div>
);

const go = (id) => document.getElementById(id)?.scrollIntoView({ behavior: "smooth", block: "nearest", inline: "center" });

export default function App() {
  const [chip, setChip] = useState("All");
  const [size, setSize] = useState("Small");
  const [bread, setBread] = useState(false);
  const [qty, setQty] = useState(1);
  const [liked, setLiked] = useState(false);
  const extra = { Small: 0, Regular: 3, Family: 8 }[size];
  const total = ((11.5 + extra + (bread ? 2 : 0)) * qty).toFixed(2);

  return (
    <main className="flex min-h-screen gap-10 overflow-x-auto bg-stone-200 p-6 font-sans">
      <Phone id="welcome">
        <div className="relative h-[500px] shrink-0 overflow-hidden bg-gradient-to-b from-sky-200 via-amber-200 to-orange-300">
          <div className="absolute right-12 top-16 h-20 w-20 rounded-full bg-yellow-100 shadow-[0_0_60px_20px_rgba(254,240,138,0.8)]" />
          <div className="absolute -left-24 bottom-20 h-56 w-[420px] rounded-[50%] bg-gradient-to-b from-lime-500 to-green-700" />
          <div className="absolute -right-32 bottom-8 h-56 w-[460px] rounded-[50%] bg-gradient-to-b from-green-600 to-green-800" />
          <div className="absolute -bottom-24 -left-10 h-48 w-[480px] rounded-[50%] bg-gradient-to-b from-orange-600 to-amber-900" />
        </div>
        <div className="flex flex-1 flex-col justify-end gap-3 p-6">
          <h1 className="text-3xl font-extrabold leading-tight">Dinner from the farm next door</h1>
          <p className="text-stone-600">Order by noon and eat what was picked this morning.</p>
          <button onClick={() => go("home")} className="mt-3 rounded-full bg-orange-600 py-4 font-bold text-white hover:bg-orange-700">Get started</button>
          <button className="rounded-full py-3 font-semibold text-orange-700 hover:bg-orange-100">I have an account</button>
        </div>
      </Phone>

      <Phone id="home">
        <StatusBar />
        <div className="flex-1 space-y-4 overflow-y-auto px-5 pb-4">
          <header className="flex items-center justify-between">
            <div>
              <p className="text-xs text-stone-500">Deliver to</p>
              <p className="flex items-center gap-1 font-bold"><MapPin size={16} className="text-orange-600" />14 Orchard Lane</p>
            </div>
            <div title="Nadia Rahman" aria-label="Nadia Rahman" className="grid h-11 w-11 place-items-center rounded-full bg-gradient-to-br from-orange-400 to-rose-500 text-sm font-bold text-white">NR</div>
          </header>
          <label className="flex items-center gap-2 rounded-2xl bg-white px-4 py-3 shadow-sm">
            <Search size={18} className="text-stone-400" />
            <input placeholder="Tomatoes, stew, bread" className="w-full bg-transparent text-sm outline-none" />
          </label>
          <div className="flex gap-2 overflow-x-auto">
            {["All", "Vegetables", "Stews", "Bakery", "Dairy"].map((c) => (
              <button key={c} onClick={() => setChip(c)} className={`shrink-0 rounded-full px-3 py-2 text-sm font-semibold ${chip === c ? "bg-orange-600 text-white" : "bg-white text-stone-600"}`}>{c}</button>
            ))}
          </div>
          <div className="flex items-baseline justify-between">
            <h2 className="text-xl font-extrabold">Near you</h2>
            <a href="#home" className="text-sm font-semibold text-orange-700">See all</a>
          </div>
          {dishes.map((d) => (
            <article key={d.name} onClick={() => go("dish")} className="cursor-pointer overflow-hidden rounded-3xl bg-white shadow-sm hover:shadow-md">
              <div className={`h-32 bg-gradient-to-br ${d.bg}`} />
              <div className="flex items-end justify-between p-4">
                <div>
                  <h3 className="font-bold">{d.name}</h3>
                  <p className="text-sm text-stone-500">{d.farm}, {d.time}</p>
                  <p className="mt-1 flex items-center gap-1 text-sm font-semibold">
                    <Star size={14} className="fill-orange-500 text-orange-500" />{d.rating}<span className="font-normal text-stone-400">({d.reviews})</span>
                  </p>
                </div>
                <button aria-label={`Add ${d.name}`} onClick={(e) => e.stopPropagation()} className="grid h-10 w-10 place-items-center rounded-full bg-orange-600 text-white"><Plus size={20} /></button>
              </div>
            </article>
          ))}
        </div>
        <nav className="flex justify-around border-t border-orange-100 bg-white py-3">
          {tabs.map(([label, Icon], i) => (
            <button key={label} className={`flex flex-col items-center gap-1 text-xs font-semibold ${i ? "text-stone-400" : "text-orange-600"}`}><Icon size={22} />{label}</button>
          ))}
        </nav>
      </Phone>

      <Phone id="dish">
        <div className={`relative h-72 shrink-0 bg-gradient-to-br ${dishes[0].bg}`}>
          <div className="absolute left-1/2 top-16 h-48 w-48 -translate-x-1/2 rounded-full bg-stone-100 p-4 shadow-2xl">
            <div className="h-full w-full rounded-full bg-[radial-gradient(circle_at_40%_35%,#fdba74,#ea580c_60%,#9a3412)]" />
          </div>
          <div className="absolute inset-x-5 top-5 flex justify-between">
            <button aria-label="Back" onClick={() => go("home")} className="grid h-11 w-11 place-items-center rounded-full bg-white shadow"><ArrowLeft size={20} /></button>
            <button aria-label="Favorite" onClick={() => setLiked(!liked)} className="grid h-11 w-11 place-items-center rounded-full bg-white shadow"><Heart size={20} className={liked ? "fill-orange-600 text-orange-600" : ""} /></button>
          </div>
        </div>
        <div className="flex-1 space-y-4 overflow-y-auto p-5">
          <div className="flex items-start justify-between gap-3">
            <div>
              <h1 className="text-2xl font-extrabold">Roast squash soup</h1>
              <p className="text-stone-500">Hillcrest Farm, 25 min</p>
            </div>
            <span className="rounded-full bg-green-100 px-3 py-1 text-xs font-bold text-green-800">Vegan</span>
          </div>
          <div className="flex justify-between rounded-2xl bg-white px-5 py-3 text-sm font-semibold">
            {[[Flame, "320 kcal"], [Clock, "25 min"], [Star, "4.9"]].map(([Icon, text]) => (
              <span key={text} className="flex items-center gap-1.5"><Icon size={18} className="text-orange-600" />{text}</span>
            ))}
          </div>
          <p className="text-stone-600">Butternut squash roasted with sage and garlic. Serves two.</p>
          <div>
            <h2 className="mb-2 font-bold">Portion</h2>
            <div className="flex rounded-full bg-orange-100 p-1">
              {["Small", "Regular", "Family"].map((s) => (
                <button key={s} onClick={() => setSize(s)} className={`flex-1 rounded-full py-2 text-sm font-semibold ${size === s ? "bg-orange-600 text-white" : "text-stone-600"}`}>{s}</button>
              ))}
            </div>
          </div>
          <label className="flex cursor-pointer items-center gap-3">
            <input type="checkbox" checked={bread} onChange={() => setBread(!bread)} className="peer sr-only" />
            <span className={`grid h-6 w-6 place-items-center rounded-md border-2 peer-focus-visible:ring-2 peer-focus-visible:ring-orange-400 ${bread ? "border-orange-600 bg-orange-600 text-white" : "border-stone-300 bg-white"}`}>{bread && <Check size={16} />}</span>
            Add a slice of sourdough (+$2)
          </label>
        </div>
        <footer className="flex items-center gap-3 border-t border-orange-100 bg-white p-5">
          <div className="flex items-center gap-3 rounded-full bg-orange-100 p-2">
            <button aria-label="Decrease quantity" onClick={() => setQty(Math.max(1, qty - 1))} className="grid h-9 w-9 place-items-center rounded-full bg-white"><Minus size={16} /></button>
            <span className="w-4 text-center font-bold">{qty}</span>
            <button aria-label="Increase quantity" onClick={() => setQty(qty + 1)} className="grid h-9 w-9 place-items-center rounded-full bg-white"><Plus size={16} /></button>
          </div>
          <button className="flex-1 rounded-full bg-orange-600 py-4 font-bold text-white hover:bg-orange-700">Add for ${total}</button>
        </footer>
      </Phone>
    </main>
  );
}
