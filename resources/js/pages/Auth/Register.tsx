import { Head, Link, useForm } from "@inertiajs/react";
import { FormEvent, useState } from "react";

export default function Register() {
    const [showPassword, setShowPassword] = useState(false);
    const [showPasswordConfirmation, setShowPasswordConfirmation] =
        useState(false);

    const { data, setData, post, processing, errors, reset } = useForm({
        store_name: "",
        name: "",
        email: "",
        password: "",
        password_confirmation: "",
    });

    const handleSubmit = (e: FormEvent<HTMLFormElement>) => {
        e.preventDefault();
        post("/register", {
            onFinish: () => reset("password", "password_confirmation"),
        });
    };

    return (
        <>
            <Head title="Daftar — Dashboard UMKM" />

            <div className="min-h-screen bg-slate-50 flex flex-col items-center justify-center px-4 py-10">
                <div className="w-full max-w-md">
                    {/* Header / Brand */}
                    <div className="text-center mb-6">
                        <div className="mx-auto mb-3 flex h-11 w-11 items-center justify-center rounded-xl bg-slate-900 text-white font-semibold text-sm shadow-sm">
                            UM
                        </div>
                        <h1 className="text-xl font-semibold tracking-tight text-slate-900">
                            Buat Akun Toko
                        </h1>
                        <p className="mt-1 text-sm text-slate-600">
                            Siapkan workspace UMKM Anda untuk impor katalog dan
                            estimasi HPP.
                        </p>
                    </div>

                    {/* Card Form */}
                    <div className="rounded-xl border border-slate-200 bg-white p-6 shadow-sm">
                        <form onSubmit={handleSubmit} className="space-y-4">
                            {/* Nama Usaha / Tenant */}
                            <div>
                                <label
                                    htmlFor="store_name"
                                    className="block text-xs font-medium text-slate-700 mb-1.5"
                                >
                                    Nama Usaha / Toko
                                </label>
                                <input
                                    id="store_name"
                                    type="text"
                                    name="store_name"
                                    autoComplete="organization"
                                    autoFocus
                                    value={data.store_name}
                                    onChange={(e) =>
                                        setData("store_name", e.target.value)
                                    }
                                    placeholder="Contoh: Kopi Nusantara"
                                    aria-invalid={Boolean(errors.store_name)}
                                    className={`w-full rounded-lg border bg-white px-3 py-2 text-sm text-slate-900 placeholder:text-slate-400 focus:outline-none focus:ring-1 ${
                                        errors.store_name
                                            ? "border-rose-500 focus:border-rose-600 focus:ring-rose-600"
                                            : "border-slate-300 focus:border-slate-900 focus:ring-slate-900"
                                    }`}
                                    required
                                />
                                {errors.store_name && (
                                    <p className="mt-1 text-xs text-rose-600">
                                        {errors.store_name}
                                    </p>
                                )}
                            </div>

                            {/* Nama Lengkap */}
                            <div>
                                <label
                                    htmlFor="name"
                                    className="block text-xs font-medium text-slate-700 mb-1.5"
                                >
                                    Nama Lengkap
                                </label>
                                <input
                                    id="name"
                                    type="text"
                                    name="name"
                                    autoComplete="name"
                                    value={data.name}
                                    onChange={(e) =>
                                        setData("name", e.target.value)
                                    }
                                    placeholder="Nama pemilik atau admin"
                                    aria-invalid={Boolean(errors.name)}
                                    className={`w-full rounded-lg border bg-white px-3 py-2 text-sm text-slate-900 placeholder:text-slate-400 focus:outline-none focus:ring-1 ${
                                        errors.name
                                            ? "border-rose-500 focus:border-rose-600 focus:ring-rose-600"
                                            : "border-slate-300 focus:border-slate-900 focus:ring-slate-900"
                                    }`}
                                    required
                                />
                                {errors.name && (
                                    <p className="mt-1 text-xs text-rose-600">
                                        {errors.name}
                                    </p>
                                )}
                            </div>

                            {/* Email */}
                            <div>
                                <label
                                    htmlFor="email"
                                    className="block text-xs font-medium text-slate-700 mb-1.5"
                                >
                                    Email
                                </label>
                                <input
                                    id="email"
                                    type="email"
                                    name="email"
                                    autoComplete="email"
                                    value={data.email}
                                    onChange={(e) =>
                                        setData("email", e.target.value)
                                    }
                                    placeholder="nama@tokoanda.id"
                                    aria-invalid={Boolean(errors.email)}
                                    className={`w-full rounded-lg border bg-white px-3 py-2 text-sm text-slate-900 placeholder:text-slate-400 focus:outline-none focus:ring-1 ${
                                        errors.email
                                            ? "border-rose-500 focus:border-rose-600 focus:ring-rose-600"
                                            : "border-slate-300 focus:border-slate-900 focus:ring-slate-900"
                                    }`}
                                    required
                                />
                                {errors.email && (
                                    <p className="mt-1 text-xs text-rose-600">
                                        {errors.email}
                                    </p>
                                )}
                            </div>

                            {/* Password */}
                            <div>
                                <label
                                    htmlFor="password"
                                    className="block text-xs font-medium text-slate-700 mb-1.5"
                                >
                                    Password
                                </label>
                                <div className="relative">
                                    <input
                                        id="password"
                                        type={
                                            showPassword ? "text" : "password"
                                        }
                                        name="password"
                                        autoComplete="new-password"
                                        value={data.password}
                                        onChange={(e) =>
                                            setData("password", e.target.value)
                                        }
                                        placeholder="Minimal 8 karakter"
                                        aria-invalid={Boolean(errors.password)}
                                        className={`w-full rounded-lg border bg-white px-3 py-2 pr-14 text-sm text-slate-900 placeholder:text-slate-400 focus:outline-none focus:ring-1 ${
                                            errors.password
                                                ? "border-rose-500 focus:border-rose-600 focus:ring-rose-600"
                                                : "border-slate-300 focus:border-slate-900 focus:ring-slate-900"
                                        }`}
                                        required
                                    />
                                    <button
                                        type="button"
                                        onClick={() =>
                                            setShowPassword((prev) => !prev)
                                        }
                                        className="absolute inset-y-0 right-0 px-3 text-xs font-medium text-slate-500 hover:text-slate-800"
                                    >
                                        {showPassword ? "Tutup" : "Lihat"}
                                    </button>
                                </div>
                                {errors.password && (
                                    <p className="mt-1 text-xs text-rose-600">
                                        {errors.password}
                                    </p>
                                )}
                            </div>

                            {/* Konfirmasi Password */}
                            <div>
                                <label
                                    htmlFor="password_confirmation"
                                    className="block text-xs font-medium text-slate-700 mb-1.5"
                                >
                                    Konfirmasi Password
                                </label>
                                <div className="relative">
                                    <input
                                        id="password_confirmation"
                                        type={
                                            showPasswordConfirmation
                                                ? "text"
                                                : "password"
                                        }
                                        name="password_confirmation"
                                        autoComplete="new-password"
                                        value={data.password_confirmation}
                                        onChange={(e) =>
                                            setData(
                                                "password_confirmation",
                                                e.target.value,
                                            )
                                        }
                                        placeholder="Ulangi password"
                                        aria-invalid={Boolean(
                                            errors.password_confirmation,
                                        )}
                                        className={`w-full rounded-lg border bg-white px-3 py-2 pr-14 text-sm text-slate-900 placeholder:text-slate-400 focus:outline-none focus:ring-1 ${
                                            errors.password_confirmation
                                                ? "border-rose-500 focus:border-rose-600 focus:ring-rose-600"
                                                : "border-slate-300 focus:border-slate-900 focus:ring-slate-900"
                                        }`}
                                        required
                                    />
                                    <button
                                        type="button"
                                        onClick={() =>
                                            setShowPasswordConfirmation(
                                                (prev) => !prev,
                                            )
                                        }
                                        className="absolute inset-y-0 right-0 px-3 text-xs font-medium text-slate-500 hover:text-slate-800"
                                    >
                                        {showPasswordConfirmation
                                            ? "Tutup"
                                            : "Lihat"}
                                    </button>
                                </div>
                                {errors.password_confirmation && (
                                    <p className="mt-1 text-xs text-rose-600">
                                        {errors.password_confirmation}
                                    </p>
                                )}
                            </div>

                            {/* Submit */}
                            <button
                                type="submit"
                                disabled={processing}
                                className="w-full rounded-lg bg-slate-900 px-4 py-2.5 text-sm font-medium text-white hover:bg-slate-800 focus:outline-none focus:ring-2 focus:ring-slate-900 focus:ring-offset-2 disabled:opacity-60 disabled:cursor-not-allowed transition-colors"
                            >
                                {processing ? "Mendaftarkan..." : "Daftar Akun"}
                            </button>
                        </form>
                    </div>

                    {/* Footer link */}
                    <p className="mt-5 text-center text-xs text-slate-600">
                        Sudah punya akun?{" "}
                        <Link
                            href="/login"
                            className="font-medium text-slate-900 hover:underline"
                        >
                            Masuk di sini
                        </Link>
                    </p>
                </div>
            </div>
        </>
    );
}
