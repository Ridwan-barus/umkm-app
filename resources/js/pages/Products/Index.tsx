import { Link, router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { ProductCard, type ProductItem } from '@/components/ProductCard';

interface PageProps {
  products: {
    data: ProductItem[];
  };
  filters: {
    status: 'published' | 'draft';
    marketplace: string;
  };
  [key: string]: unknown;
}

const MARKETPLACES = [
  { value: 'all', label: 'All Marketplaces' },
  { value: 'shopee', label: 'Shopee' },
  { value: 'tiktok', label: 'TikTok Shop' },
  { value: 'tokopedia', label: 'Tokopedia' },
];

export default function ProductsIndex() {
  const { products, filters, flash } = usePage<PageProps & { flash?: { message?: unknown } }>().props;
  const [selectedTag, setSelectedTag] = useState<string | null>(null);

  const importForm = useForm<{ file: File | null }>({ file: null });

  const switchTab = (status: 'published' | 'draft') => {
    router.get('/products', { status, marketplace: filters.marketplace }, { preserveState: true });
  };

  const switchMarketplace = (marketplace: string) => {
    router.get('/products', { status: filters.status, marketplace }, { preserveState: true });
  };

  const submitImport = (e: React.FormEvent) => {
    e.preventDefault();
    if (!importForm.data.file) return;
    importForm.post('/products/imports', {
      forceFormData: true,
      onSuccess: () => importForm.reset(),
    });
  };

  return (
    <div className="mx-auto max-w-6xl p-6 flex flex-col gap-6">
      <header className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-xl font-bold text-slate-900">UMKM Product Intelligence</h1>
          <p className="text-sm text-slate-600">
            Impor Excel/CSV lintas marketplace, kelola Draft AI, dan analisis produk Published.
          </p>
        </div>

        <form onSubmit={submitImport} className="flex items-center gap-2">
          <input
            type="file"
            accept=".csv,.xlsx"
            onChange={(e) => importForm.setData('file', e.target.files?.[0] ?? null)}
            className="text-xs text-slate-600"
          />
          <button
            type="submit"
            disabled={importForm.processing || !importForm.data.file}
            className="rounded-lg bg-slate-900 px-3 py-2 text-xs font-medium text-white disabled:opacity-50"
          >
            Impor Excel/CSV
          </button>
        </form>
      </header>

      {typeof flash?.message === 'string' && (
        <div className="rounded-lg border border-emerald-200 bg-emerald-50 px-4 py-2.5 text-sm text-emerald-800">
          {flash.message}
        </div>
      )}

      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 pb-3">
        <div className="flex gap-2">
          <button
            type="button"
            onClick={() => switchTab('published')}
            className={`rounded-lg px-3 py-1.5 text-sm font-medium ${
              filters.status === 'published' ? 'bg-slate-900 text-white' : 'bg-slate-100 text-slate-700'
            }`}
          >
            Published
          </button>
          <button
            type="button"
            onClick={() => switchTab('draft')}
            className={`rounded-lg px-3 py-1.5 text-sm font-medium ${
              filters.status === 'draft' ? 'bg-slate-900 text-white' : 'bg-slate-100 text-slate-700'
            }`}
          >
            Draft
          </button>
        </div>

        <select
          value={filters.marketplace}
          onChange={(e) => switchMarketplace(e.target.value)}
          className="rounded-lg border border-slate-300 px-3 py-1.5 text-sm text-slate-800"
        >
          {MARKETPLACES.map((mp) => (
            <option key={mp.value} value={mp.value}>
              {mp.label}
            </option>
          ))}
        </select>
      </div>

      {selectedTag && (
        <div className="rounded-lg border border-sky-200 bg-sky-50 px-4 py-2.5 text-xs text-sky-900 flex items-center justify-between">
          <span>Konteks AI aktif: <strong>@{selectedTag}</strong> (read-only, berbasis rating & penjualan)</span>
          <button type="button" onClick={() => setSelectedTag(null)} className="underline">
            Lepas tag
          </button>
        </div>
      )}

      <section className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {products.data.map((item) => (
          <ProductCard
            key={item.id}
            product={item}
            onAnalyze={(p) => setSelectedTag(p.title)}
          />
        ))}
      </section>

      <footer className="text-xs text-slate-500">
        <Link href="/products?status=draft" className="underline">
          Lihat semua draft yang menunggu review manusia
        </Link>
      </footer>
    </div>
  );
}
