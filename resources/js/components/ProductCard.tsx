import { Link } from "@inertiajs/react";

export interface ProductItem {
    id: number;
    status: "published" | "draft";
    origin: "csv_import" | "ai_agent";
    marketplace: string;
    title: string;
    price: string;
    estimated_hpp?: string | null;
    estimated_fee_tax?: string | null;
    estimated_margin_pct?: string | null;
    rating?: string | null;
    sales_count: number;
}

interface ProductCardProps {
    product: ProductItem;
    onAnalyze?: (product: ProductItem) => void;
}

export function ProductCard({ product, onAnalyze }: ProductCardProps) {
    const isDraft = product.status === "draft";

    return (
        <article className="rounded-xl border border-slate-200 bg-white p-4 shadow-sm flex flex-col gap-3">
            <div className="flex items-start justify-between gap-2">
                <div>
                    <span className="text-xs font-medium uppercase tracking-wide text-slate-500">
                        {product.marketplace}
                    </span>
                    <h3 className="text-sm font-semibold text-slate-900">
                        {product.title}
                    </h3>
                </div>
                <span
                    className={
                        isDraft
                            ? "rounded-full bg-amber-100 px-2.5 py-0.5 text-xs font-medium text-amber-800"
                            : "rounded-full bg-emerald-100 px-2.5 py-0.5 text-xs font-medium text-emerald-800"
                    }
                >
                    {isDraft ? "Draft" : "Published"}
                </span>
            </div>

            <div className="grid grid-cols-2 gap-2 text-xs text-slate-700">
                <div>
                    Harga:{" "}
                    <strong className="tabular-nums">Rp {product.price}</strong>
                </div>
                {isDraft ? (
                    <div>
                        Margin:{" "}
                        <strong className="tabular-nums">
                            {product.estimated_margin_pct ?? "-"}%
                        </strong>
                    </div>
                ) : (
                    <div>
                        Rating:{" "}
                        <strong className="tabular-nums">
                            {product.rating ?? "-"}
                        </strong>{" "}
                        · Terjual{" "}
                        <strong className="tabular-nums">
                            {product.sales_count}
                        </strong>
                    </div>
                )}
            </div>

            {isDraft && (
                <div className="rounded-lg bg-slate-50 p-2.5 text-xs text-slate-600 flex flex-col gap-1">
                    <div className="flex justify-between">
                        <span>Estimasi HPP</span>
                        <span className="tabular-nums">
                            Rp {product.estimated_hpp ?? "-"}
                        </span>
                    </div>
                    <div className="flex justify-between">
                        <span>Fee & Pajak Marketplace</span>
                        <span className="tabular-nums">
                            Rp {product.estimated_fee_tax ?? "-"}
                        </span>
                    </div>
                </div>
            )}

            <div className="mt-auto flex items-center justify-end gap-2 pt-2">
                {isDraft ? (
                    <Link
                        href={`/products/${product.id}/edit`}
                        className="rounded-lg bg-slate-900 px-3 py-1.5 text-xs font-medium text-white hover:bg-slate-800"
                    >
                        Edit Draft
                    </Link>
                ) : (
                    <button
                        type="button"
                        onClick={() => onAnalyze?.(product)}
                        className="rounded-lg border border-slate-300 px-3 py-1.5 text-xs font-medium text-slate-800 hover:bg-slate-50"
                    >
                        Analisis AI
                    </button>
                )}
            </div>
        </article>
    );
}
