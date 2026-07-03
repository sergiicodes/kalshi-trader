"use client";

import React, { useEffect, useState } from "react";

interface Market {
  ticker: string;
  title: string;
  status: string;
  yes_bid: number;   // cents
  yes_ask: number;   // cents
  volume: number;
  open_interest: number;
  close_time?: string;
  updated_at: string;
}

interface MarketsResponse {
  markets: Market[];
}

const API_BASE = process.env.NEXT_PUBLIC_API_BASE || "http://localhost:8000";

export default function KalshiTerminal() {
  const [markets, setMarkets] = useState<Market[]>([]);
  const [loading, setLoading] = useState(true);
  const [lastUpdated, setLastUpdated] = useState<string>("");
  const [error, setError] = useState<string | null>(null);
  const [search, setSearch] = useState("");

  async function fetchMarkets() {
    try {
      setError(null);
      const res = await fetch(`${API_BASE}/api/markets`, { cache: "no-store" });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const data: MarketsResponse = await res.json();
      if (data.error) {
        setError(data.error);
      }
      setMarkets(data.markets || []);
      setLastUpdated(new Date().toLocaleTimeString());
    } catch (e: any) {
      setError(e.message || "Failed to fetch markets");
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    fetchMarkets();
    const id = setInterval(fetchMarkets, 8000);
    return () => clearInterval(id);
  }, []);

  const filteredMarkets = markets.filter((m) => {
    const q = search.toLowerCase().trim();
    if (!q) return true;
    return (
      m.ticker.toLowerCase().includes(q) ||
      m.title.toLowerCase().includes(q)
    );
  });

  function formatCents(cents: number): string {
    const val = (cents / 100).toFixed(2);
    return val;
  }

  return (
    <div className="min-h-screen bg-zinc-950 text-zinc-200 font-sans">
      <header className="border-b border-zinc-800 bg-zinc-950/80 backdrop-blur sticky top-0 z-10">
        <div className="max-w-7xl mx-auto px-6 py-4 flex items-center justify-between">
          <div>
            <h1 className="text-2xl font-semibold tracking-tighter">Kalshi Terminal</h1>
            <p className="text-xs text-zinc-500">Personal research &amp; execution • read-only MVP</p>
          </div>
          <div className="flex items-center gap-4 text-sm">
            <div className="px-3 py-1 rounded bg-zinc-900 border border-zinc-800">
              {lastUpdated ? `Updated ${lastUpdated}` : "Loading..."}
            </div>
            <button
              onClick={fetchMarkets}
              className="px-3 py-1 rounded border border-zinc-700 hover:bg-zinc-900 active:bg-zinc-800"
            >
              Refresh
            </button>
          </div>
        </div>
      </header>

      <main className="max-w-7xl mx-auto px-6 py-6">
        <div className="mb-4 flex flex-wrap items-center gap-3 justify-between">
          <div className="flex items-center gap-3">
            <div className="text-sm uppercase tracking-[2px] text-zinc-500">Markets</div>
            <div className="text-xs px-2 py-0.5 rounded bg-emerald-950 text-emerald-400 border border-emerald-900">
              LIVE (public demo data)
            </div>
            <div className="text-xs text-zinc-400">
              {filteredMarkets.length} / {markets.length} shown
            </div>
          </div>

          <div className="flex items-center gap-2">
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Filter ticker or title..."
              className="bg-zinc-900 border border-zinc-800 text-sm px-3 py-1 rounded w-64 focus:outline-none focus:border-zinc-600 placeholder:text-zinc-600"
            />
            <button
              onClick={fetchMarkets}
              className="px-3 py-1 rounded border border-zinc-700 hover:bg-zinc-900 active:bg-zinc-800 text-sm"
            >
              Refresh
            </button>
            <div className="px-3 py-1 rounded bg-zinc-900 border border-zinc-800 text-sm text-zinc-400">
              {lastUpdated ? `Updated ${lastUpdated}` : "—"}
            </div>
          </div>
        </div>

        {error && (
          <div className="mb-4 rounded border border-red-900 bg-red-950/50 px-4 py-2 text-sm text-red-400">
            Error fetching markets: {error}. Is the stack running? (api-gateway on :8000)
          </div>
        )}

        {loading && markets.length === 0 ? (
          <div className="text-zinc-400 py-12">Loading markets from gateway...</div>
        ) : (
          <div className="overflow-x-auto border border-zinc-800 rounded-xl bg-zinc-900">
            <table className="w-full text-sm">
              <thead>
                <tr className="text-left text-zinc-400 border-b border-zinc-800">
                  <th className="py-3 px-4 font-medium">Ticker</th>
                  <th className="py-3 px-4 font-medium">Title</th>
                  <th className="py-3 px-4 font-medium text-right">Yes Bid</th>
                  <th className="py-3 px-4 font-medium text-right">Yes Ask</th>
                  <th className="py-3 px-4 font-medium text-right">Spread</th>
                  <th className="py-3 px-4 font-medium text-right">Volume</th>
                  <th className="py-3 px-4 font-medium">Status</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-zinc-800">
                {filteredMarkets.length === 0 && !loading && (
                  <tr>
                    <td colSpan={7} className="px-4 py-8 text-center text-zinc-500">
                      No matching markets. {markets.length > 0 ? "Try clearing the filter." : "No data yet — ensure market-gateway has polled successfully."}
                    </td>
                  </tr>
                )}
                {filteredMarkets.map((m) => {
                  const spread = m.yes_ask - m.yes_bid;
                  const isOpen = m.status === "open";
                  return (
                    <tr key={m.ticker} className="hover:bg-zinc-950/60">
                      <td className="px-4 py-2.5 font-mono text-emerald-400">{m.ticker}</td>
                      <td className="px-4 py-2.5 max-w-[520px] truncate text-zinc-300" title={m.title}>
                        {m.title}
                      </td>
                      <td className="px-4 py-2.5 text-right font-mono tabular-nums">
                        {formatCents(m.yes_bid)}
                      </td>
                      <td className="px-4 py-2.5 text-right font-mono tabular-nums">
                        {formatCents(m.yes_ask)}
                      </td>
                      <td className="px-4 py-2.5 text-right font-mono tabular-nums text-amber-400">
                        {spread > 0 ? formatCents(spread) : "—"}
                      </td>
                      <td className="px-4 py-2.5 text-right font-mono tabular-nums text-zinc-400">
                        {m.volume.toLocaleString()}
                      </td>
                      <td className="px-4 py-2.5">
                        <span
                          className={`inline-block text-xs px-2 py-0.5 rounded ${
                            isOpen
                              ? "bg-emerald-950 text-emerald-400 border border-emerald-900"
                              : "bg-zinc-800 text-zinc-400"
                          }`}
                        >
                          {m.status}
                        </span>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        )}

        <div className="mt-6 text-xs text-zinc-500 space-y-1">
          <div>• Data polled from Kalshi public /markets by market-gateway → Postgres + NATS events.</div>
          <div>• Prices in dollars (stored as integer cents internally). Auto-refreshes ~every 8s.</div>
          <div>• Slice 1 complete. Slice 2: basic risk checks + /api/orders/review (see form below).</div>
        </div>

        {/* Slice 2: minimal review form */}
        <div className="mt-10 border-t border-zinc-800 pt-6">
          <div className="mb-3 text-sm uppercase tracking-[2px] text-zinc-500">Order Review (Slice 2)</div>
          <ReviewForm apiBase={API_BASE} />
        </div>
      </main>
    </div>
  );
}

function ReviewForm({ apiBase }: { apiBase: string }) {
  const [ticker, setTicker] = useState("KXHIGHNY-25");
  const [side, setSide] = useState<"yes" | "no">("yes");
  const [priceCents, setPriceCents] = useState(56);
  const [quantity, setQuantity] = useState(5);
  const [result, setResult] = useState<any>(null);
  const [busy, setBusy] = useState(false);

  async function submitReview() {
    setBusy(true);
    setResult(null);
    try {
      const res = await fetch(`${apiBase}/api/orders/review`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          ticker,
          side,
          price_cents: priceCents,
          quantity,
        }),
      });
      const data = await res.json();
      setResult(data);
    } catch (e: any) {
      setResult({ approved: false, message: "Network error: " + e.message });
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="rounded-xl border border-zinc-800 bg-zinc-900 p-4 text-sm">
      <div className="grid grid-cols-1 md:grid-cols-5 gap-3 mb-3">
        <div>
          <div className="text-[10px] text-zinc-500 mb-1">TICKER</div>
          <input value={ticker} onChange={e => setTicker(e.target.value)} className="w-full bg-black border border-zinc-800 px-2 py-1 font-mono rounded" />
        </div>
        <div>
          <div className="text-[10px] text-zinc-500 mb-1">SIDE</div>
          <select value={side} onChange={e => setSide(e.target.value as any)} className="w-full bg-black border border-zinc-800 px-2 py-1 rounded">
            <option value="yes">YES</option>
            <option value="no">NO</option>
          </select>
        </div>
        <div>
          <div className="text-[10px] text-zinc-500 mb-1">PRICE (cents)</div>
          <input type="number" value={priceCents} onChange={e => setPriceCents(parseInt(e.target.value || "0"))} className="w-full bg-black border border-zinc-800 px-2 py-1 font-mono rounded" />
        </div>
        <div>
          <div className="text-[10px] text-zinc-500 mb-1">QUANTITY</div>
          <input type="number" value={quantity} onChange={e => setQuantity(parseInt(e.target.value || "0"))} className="w-full bg-black border border-zinc-800 px-2 py-1 font-mono rounded" />
        </div>
        <div className="flex items-end">
          <button
            onClick={submitReview}
            disabled={busy}
            className="w-full px-4 py-1.5 rounded bg-emerald-600 hover:bg-emerald-500 disabled:bg-zinc-700 text-sm font-medium"
          >
            {busy ? "Checking..." : "Review Order"}
          </button>
        </div>
      </div>

      {result && (
        <div className={`mt-2 p-3 rounded border text-xs ${result.approved ? "border-emerald-800 bg-emerald-950/40" : "border-red-900 bg-red-950/30"}`}>
          <div className="font-medium mb-1">
            {result.approved ? "✓ APPROVED" : "✗ REJECTED"}
          </div>
          <div className="text-zinc-300">{result.message}</div>
          {result.confirmation_token && (
            <div className="mt-2 font-mono break-all text-emerald-400">
              Token: {result.confirmation_token} (expires in {result.expires_in_seconds}s)
            </div>
          )}
          {result.estimated_exposure_cents != null && (
            <div className="text-zinc-400 mt-1">Est. exposure: ${(result.estimated_exposure_cents / 100).toFixed(2)}</div>
          )}
        </div>
      )}
      <div className="text-[10px] text-zinc-600 mt-2">Calls /api/orders/review → risk-service. Token is short-lived (demo, in-memory).</div>
    </div>
  );
}
