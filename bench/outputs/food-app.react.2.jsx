import { useState } from "react";
import { MapPin, Search, Star, Plus, Minus, House, Compass, ShoppingBasket, User, ArrowLeft, Heart, Flame, Clock, Leaf, Check, Signal, Wifi, BatteryFull } from "lucide-react";

const photo = {
  farm: "radial-gradient(circle at 78% 20%,#fde68a 0 9%,transparent 10%),linear-gradient(172deg,transparent 55%,#65a30d 56% 70%,#3f6212 71%),linear-gradient(180deg,#fdba74,#fed7aa 60%,#a3e635)",
  soup: "radial-gradient(circle at 50% 52%,#fdba74 0 8%,#ea580c 9% 30%,#fff7ed 31% 37%,transparent 38%),linear-gradient(135deg,#78350f,#b45309)",
  tart: "radial-gradient(circle at 40% 45%,#dc2626 0 12%,transparent 13%),radial-gradient(circle at 62% 58%,#ef4444 0 11%,transparent 12%),radial-gradient(circle at 50% 50%,#fbbf24 0 34%,#b45309 35% 40%,transparent 41%),linear-gradient(135deg,#365314,#65a30d)",
  loaf: "radial-gradient(ellipse at 50% 55%,#fcd34d 0 18%,#d97706 34%,#92400e 40%,transparent 41%),linear-gradient(135deg,#fef3c7,#d6d3d1)",
};

const dishes = [
  ["Roast squash soup", "Hillcrest Farm", "25 min", "4.9", 212, photo.soup],
  ["Tomato galette", "Three Oaks", "35 min", "4.7", 98, photo.tart],
  ["Buttermilk loaf", "Mill Road Bakery", "20 min", "4.8", 340, photo.loaf],
];

const primary = "w-full rounded-full bg-orange-600 py-4 font-semibold text-white active:bg-orange-700";

const Phone = ({ children }) => (
  <div className="relative flex h-[844px] w-[390px] shrink-0 flex-col overflow-hidden rounded-[44px] bg-orange-50 text-stone-900 shadow-2xl">{children}</div>
);

const Status = () => (
  <div className="flex shrink-0 items-center justify-between px-7 pb-2 pt-4 text-sm font-semibold">
    <span>9:41</span>
    <span className="flex gap-1.5"><Signal size={16} /><Wifi size={16} /><BatteryFull size={18} /></span>
  </div>
);

const Welcome = ({ go }) => (
  <Phone>
    <div className="h-[480px] shrink-0 rounded-b-[40px]" style={{ background: photo.farm }} />
    <div className="flex flex-1 flex-col p-7">
      <h1 className="text-4xl font-bold leading-tight tracking-tight">Dinner from the farm next door</h1>
      <p className="mt-3 text-stone-600">Order by noon and eat what was picked this morning.</p>
      <div className="mt-auto space-y-2">
        <button onClick={() => go("home")} className={primary}>Get started</button>
        <button className="w-full rounded-full py-3 font-semibold text-orange-700 hover:bg-orange-100">I have an account</button>
      </div>
    </div>
  </Phone>
);

const Home = ({ go }) => {
  const [filter, setFilter] = useState("All");
  return (
    <Phone>
      <Status />
      <div className="flex-1 overflow-y-auto px-5 pb-4">
        <header className="flex items-center justify-between py-3">
          <div>
            <p className="text-xs text-stone-500">Deliver to</p>
            <p className="flex items-center gap-1 font-semibold"><MapPin size={16} className="text-orange-600" />14 Orchard Lane</p>
          </div>
          <div aria-label="Nadia Rahman" title="Nadia Rahman" className="grid h-11 w-11 place-items-center rounded-full bg-orange-200 font-semibold text-orange-800">NR</div>
        </header>
        <label className="flex items-center gap-3 rounded-2xl bg-white px-4 py-3 shadow-sm">
          <Search size={18} className="text-stone-400" />
          <input placeholder="Tomatoes, stew, bread" className="w-full bg-transparent outline-none" />
        </label>
        <div className="my-4 flex gap-2 overflow-x-auto">
          {["All", "Vegetables", "Stews", "Bakery", "Dairy"].map((f) => (
            <button key={f} onClick={() => setFilter(f)} className={`shrink-0 rounded-full px-3.5 py-2 text-sm font-medium ${filter === f ? "bg-orange-600 text-white" : "bg-white text-stone-600"}`}>{f}</button>
          ))}
        </div>
        <div className="mb-3 flex items-baseline justify-between">
          <h2 className="text-xl font-bold">Near you</h2>
          <a href="#" className="text-sm font-semibold text-orange-700">See all</a>
        </div>
        <div className="space-y-4">
          {dishes.map(([name, farm, time, rating, reviews, bg]) => (
            <article key={name} onClick={() => go("dish")} className="cursor-pointer overflow-hidden rounded-3xl bg-white shadow-sm">
              <div className="h-36" style={{ background: bg }} />
              <div className="flex items-end justify-between p-4">
                <div>
                  <h3 className="font-semibold">{name}</h3>
                  <p className="text-sm text-stone-500">{farm}, {time}</p>
                  <p className="mt-1 flex items-center gap-1 text-sm font-medium"><Star size={14} className="fill-amber-400 text-amber-400" />{rating}<span className="text-stone-400">({reviews})</span></p>
                </div>
                <button aria-label={`Add ${name}`} onClick={(e) => e.stopPropagation()} className="grid h-10 w-10 place-items-center rounded-full bg-orange-600 text-white"><Plus size={20} /></button>
              </div>
            </article>
          ))}
        </div>
      </div>
      <nav className="flex shrink-0 justify-around border-t border-orange-100 bg-white pb-6 pt-3">
        {[["Home", House], ["Browse", Compass], ["Basket", ShoppingBasket], ["You", User]].map(([label, Icon], i) => (
          <button key={label} className={`flex flex-col items-center gap-1 text-xs font-medium ${i ? "text-stone-400" : "text-orange-600"}`}><Icon size={22} />{label}</button>
        ))}
      </nav>
    </Phone>
  );
};

const Dish = ({ go }) => {
  const [size, setSize] = useState("Small");
  const [bread, setBread] = useState(false);
  const [qty, setQty] = useState(1);
  const [liked, setLiked] = useState(false);
  const total = ((11.5 + (bread ? 2 : 0)) * qty).toFixed(2);
  const round = "grid h-11 w-11 place-items-center rounded-full bg-white/90 shadow";
  return (
    <Phone>
      <div className="relative h-80 shrink-0" style={{ background: photo.soup }}>
        <div className="absolute inset-x-5 top-6 flex justify-between">
          <button aria-label="Back" onClick={() => go("home")} className={round}><ArrowLeft size={20} /></button>
          <button aria-label="Favorite" onClick={() => setLiked(!liked)} className={round}><Heart size={20} className={liked ? "fill-orange-600 text-orange-600" : ""} /></button>
        </div>
      </div>
      <div className="relative -mt-6 flex-1 overflow-y-auto rounded-t-[32px] bg-orange-50 px-6 py-5">
        <div className="flex items-start justify-between gap-3">
          <div>
            <h1 className="text-2xl font-bold">Roast squash soup</h1>
            <p className="text-stone-500">Hillcrest Farm, 25 min</p>
          </div>
          <span className="flex items-center gap-1 rounded-full bg-lime-100 px-3 py-1 text-sm font-semibold text-lime-800"><Leaf size={14} />Vegan</span>
        </div>
        <div className="my-4 flex justify-between rounded-2xl bg-white px-5 py-3 text-sm font-medium">
          {[[Flame, "320 kcal"], [Clock, "25 min"], [Star, "4.9"]].map(([Icon, text]) => (
            <span key={text} className="flex items-center gap-1.5"><Icon size={16} className="text-orange-600" />{text}</span>
          ))}
        </div>
        <p className="text-stone-600">Butternut squash roasted with sage and garlic. Serves two.</p>
        <h2 className="mb-2 mt-4 font-semibold">Portion</h2>
        <div className="flex rounded-full bg-orange-100 p-1">
          {["Small", "Regular", "Family"].map((s) => (
            <button key={s} onClick={() => setSize(s)} className={`flex-1 rounded-full py-2 text-sm font-semibold ${size === s ? "bg-white text-orange-700 shadow" : "text-stone-500"}`}>{s}</button>
          ))}
        </div>
        <label className="mt-4 flex cursor-pointer items-center gap-3">
          <input type="checkbox" checked={bread} onChange={() => setBread(!bread)} className="peer sr-only" />
          <span className={`grid h-6 w-6 place-items-center rounded-md border-2 peer-focus-visible:ring-2 ${bread ? "border-orange-600 bg-orange-600 text-white" : "border-stone-300 bg-white"}`}>{bread && <Check size={16} />}</span>
          Add a slice of sourdough (+$2)
        </label>
      </div>
      <div className="flex shrink-0 items-center gap-4 bg-orange-50 px-6 pb-7 pt-3">
        <div className="flex items-center gap-4 rounded-full bg-white px-4 py-3.5">
          <button aria-label="Decrease" onClick={() => setQty(Math.max(1, qty - 1))}><Minus size={18} /></button>
          <span className="w-4 text-center font-semibold">{qty}</span>
          <button aria-label="Increase" onClick={() => setQty(qty + 1)}><Plus size={18} /></button>
        </div>
        <button className={primary}>Add for ${total}</button>
      </div>
    </Phone>
  );
};

export default function App() {
  const [active, setActive] = useState("welcome");
  const go = (id) => {
    setActive(id);
    document.getElementById(id)?.scrollIntoView({ behavior: "smooth", block: "nearest", inline: "center" });
  };
  return (
    <main className="flex min-h-screen gap-10 overflow-x-auto bg-stone-200 p-10 font-sans">
      {[["welcome", "Welcome", Welcome], ["home", "Home", Home], ["dish", "Dish", Dish]].map(([id, label, Screen]) => (
        <section key={id} id={id} className="shrink-0">
          <h2 className={`mb-3 text-sm font-semibold ${active === id ? "text-orange-700" : "text-stone-500"}`}>{label}</h2>
          <Screen go={go} />
        </section>
      ))}
    </main>
  );
}
