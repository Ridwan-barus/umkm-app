import { FormEvent, useEffect, useRef, useState } from 'react';

export interface AiChatMessage {
    id: string;
    role: 'user' | 'assistant';
    content: string;
    tag?: string | null;
    createdAt: string;
}

interface Props {
  activeTag?: string | null;
  onClearTag?: () => void;
  initialMessages?: AiChatMessage[];
  /** Opsional: sambungkan ke endpoint/handler AI Laravel Rust Anda. Jika tidak ada, pakai respons simulasi lokal. */
  onSendPrompt?: (payload: { prompt: string; tag?: string | null }) => Promise<string | void>;
}

const QUICK_PROMPTS = [
  'Hitung estimasi HPP & margin draft',
  'Ringkas performa rating & penjualan',
  'Cek preset fee marketplace',
];

export function AiChatDrawer({ activeTag, onClearTag, initialMessages = [], onSendPrompt }: Props) {
    const [isOpen, setIsOpen] = useState(false);
    const [prompt, setPrompt] = useState("");
    const [sending, setSending] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [messages, setMessages] = useState<AiChatMessage[]>(initialMessages);

    const listEndRef = useRef<HTMLDivElement | null>(null);
    const inputRef = useRef<HTMLTextAreaElement | null>(null);

    // open drawer automatically when user click 'analysis ai' button
    useEffect(() => {
        if (activeTag) {
            setIsOpen(true);
        }
    }, [activeTag]);

    // close drawer with 'escape' button
    useEffect(() => {
        if (!isOpen) return;
        const onKeyDown = (e: KeyboardEvent) => {
            if (e.key === 'Escape') setIsOpen(false);
        };
        window.addEventListener('keydown', onKeyDown);
        inputRef.current?.focus();
        return () => window.removeEventListener('keydown', onKeyDown);
    }, [isOpen]);

    // auto-scroll to latest chat
    useEffect(() => {
        listEndRef.current?.scrollIntoView({ behavior: 'smooth' });
    }, [messages, isOpen]);

    // send message prompt to ai
    const sendMessage = async (rawPrompt: string) => {
        const trimmed = rawPrompt.trim();
        if (trimmed || sending) return;

        setError(null);
        const now = new Date().toLocaleTimeString('id-ID', {
            hour: '2-digit',
            minute: '2-digit',
        });

        const userMsg: AiChatMessage = {
            id: `${Date.now()}-u`,
            role: 'user',
            content: trimmed,
            tag: activeTag ?? null,
            createdAt: now,
        };

        setMessages((prev) => [...prev, userMsg]);
        setPrompt("");
        setSending(true);

        try {
            let replyText = '';
            if (onSendPrompt) {
                const res = await onSendPrompt({ prompt: trimmed, tag: activeTag });
                replyText = typeof res === 'string' && res.trim().length > 0
                    ? res
                    : "Permintaan diproses. Cek tab Draft atau panel analisis untuk melihat hasilnya.";
            } else {
                replyText = activeTag
                    ? `Konteks read-only untuk @${activeTag} diterima. Hubungkan onSendPrompt ke endpoint AI agent (Published Analyst) untuk hasil live.`
                    : "Permintaan draft/HPP diterima. Hubungkan onSendPrompt ke endpoint AI agent (Draft Architect) untuk hasil live.";
            }

            setMessages((prev) => [
                ...prev,
                {
                    id: `${Date.now()}-a`,
                    role: 'assistant',
                    content: replyText,
                    createdAt: new Date().toLocaleTimeString('id-ID', {
                        hour: '2-digit',
                        minute: '2-digit',
                    }),
                },
            ]);
        } catch {
            setError("Gagal mengirim pesan. Coba lagi beberapa saat.");
        } finally {
            setSending(false);
        }
    };

    // submit prompt message
    const handleSubmit = (e: FormEvent<HTMLFormElement>) => {
        e.preventDefault();
        void sendMessage(prompt);
    };

    return (
        <>
            {/*Backdrop overlay when drawer is open*/ }
    {isOpen && (
            <div
                aria-hidden="true"
                onClick={() => setIsOpen(false)}
                className='fixed inset-0 z-40 bg-slate-900/25 backdrop-blur-[1px] sm:bg-transparent sm:backdrop-blur-none'
            />
        )}
    {/*Drawer ai agent chat*/ }
    {isOpen && (
            <aside role="dialog" aria-label='Asisten Chat AI Agent'
                className='fixed bottom-22 right-5 z-50 flex h-[min(34rem, calc(100vh-7.5rem))] w-[min(24rem,calc(100vw-2.5rem))] flex-col overflow-hidden rounded-xl border border-slate-200 bg-white shadow-xl'>

                {/*Header*/}
                <div className='flex items-center justify-between border-b border-slate-200 bg-slate-900 px-4 py-3 text-white'>
                    <div className='min-w-0'>
                        <div className='flex items-center gap-2'>
                            <span className='h-2 w-2 rounded-full bg-emeral-400' />
                            <h2 className='text-sm font-semibold truncate'>Asisten AI</h2>
                        </div>
                        <p className='text-[11px] text-slate-300 truncate'>Draft HPP & Analisis read-only (@tag)</p>
                    </div>

                <button type='button' onClick={() => setIsOpen(false)} aria-label='Tutup Chat'
                    className='rounded-lg px-2 py-1 text-xs font-medium text-slate-200 hover:bg-slate-800 hover:text-white'>
                    Tutup
                    </button>
            </div>

            {/*Context chip @tag active*/}
            {activeTag && (
                <div className='flex items-center justify-between gap-2 border-b border-sky-200 bg-sky-50 px-3 py-2 text-xs text-sky-900'>
                    <span className='truncate'>
                        Context: <strong>@{activeTag}</strong>
                    </span>
                    {onClearTag && (
                        <button type='button' onClick={onClearTag}
                            className='shrink-0 font-medium underline hover:text-sky-700'>
                            Lepas
                        </button>
                    )}
                </div>
            )}

            {/*Riwayat Chat*/}
            <div className='flex-1 space-y-3 overflow-y-auto bg-slate-50/70 p-3.5'>
                {messages.length === 0 ? (
                    <div className='rounded-xl border border-slate-200 bg-white p-3.5 text-xs text-slate-600 shadow-sm'>
                        <p className='font-medium text-slate-900'>Mulai diskusi dengan AI</p>
                        <p className='mt-1 leading-relaxed'>
                            Tanyakan estimasi HPP/margin untuk draft baru, atau pilih produk Published untuk analisis berbasis rating &amp; penjualan.
                        </p>
                        <div className='mt-3 flex flex-wrap gap-1.5'>
                            {QUICK_PROMPTS.map((item) => (
                                <button key={item} type='button' onClick={() => void sendMessage(item)}
                                    className='rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1 text-[11px] font-medium text-slate-700 hover:bg-slate-100'>
                                    {item}
                                </button>
                            ))}
                        </div>
                    </div>
                ) : (
                    messages.map((msg) => {
                        const isUser = msg.role === 'user';

                        return (
                            <div
                                key={msg.id}
                                className={`flex flex-col ${isUser ? 'items-end' : 'items-start'}`}
                            >
                                {msg.tag && (
                                    <span className='mb-1 rounded-full bg-sky-100 px-2 py-0.5 text-[10px] font-medium text-sky-800'>
                                        @{msg.tag}
                                    </span>
                                )}
                                <div
                                    className={`max-w-[85%] rounded-xl px-3 py-2 text-xs leading-relaxed shadow-sm ${isUser
                                            ? 'bg-slate-900 text-white'
                                            : 'border border-slate-200 bg-white text-slate-800'
                                        }`}
                                >
                                    {msg.content}
                                </div>
                                <span className='mt-1 text-[10px] text-slate-400'>
                                    {msg.createdAt}
                                </span>
                            </div>
                        );
                    })
                )}

                {sending && (
                    <div className='flex items-center gap-2 text-xs text-slate-500'>
                        <span className='h-1.5 w-1.5 animate-pulse rounded-full bg-slate-500' />
                        AI sedang memproses...
                    </div>
                )}

                {error && (
                    <div className='rounded-lg border border-rose-200 bg-rose-50 px-3 py-2 text-xs text-rose-700'>
                        {error}
                    </div>
                )}

                <div ref={listEndRef}/>
            </div>

            {/*Input Form*/}
            <form onSubmit={handleSubmit} className='border-t border-slate-200 bg-white p-3'>
                <div className='flex item-end gap-2'>
                    <textarea
                        ref={inputRef}
                        rows={2}
                        value={prompt}
                        onChange={(e) => setPrompt(e.target.value)}
                        onKeyDown={(e) => {
                            if (e.key === 'Enter' && !e.shiftKey) {
                                e.preventDefault();
                                void sendMessage(prompt);
                            }
                        }}
                        placeholder='Tulis bahan baku, HPP, atau pertanyaan produk...'
                        className='flex-1 resize-none rounded-lg border border-slate-300 bg-white px-3 py-2 text-xs text-slate-900 placeholder:text-slate-400 focus:border-slate-900 focus:outline-none focus:ring-1 focus:ring-slate-900'
                    />
                    <button
                        type='submit'
                        disabled={sending || !prompt.trim()}
                        className='rounded-lg bg-slate-900 px-3 py-2 text-xs font-medium text-white hover:bg-slate-800 disabled:cursor-not-allowed disabled:opacity-50'
                    >
                        Kirim
                    </button>
                </div>
            </form>
        </aside>
    )}
    {/*FAB in corner*/ }
    <button
        type="button"
        onClick={() => setIsOpen((prev) => !prev)}
        aria-expanded={isOpen}
        aria-label={isOpen ? 'Sembunyikan Chat AI' : 'Buka Chat AI'}
        className="fixed bottom-5 right-5 z-50 flex h-13 items-center gap-2 rounded-full bg-slate-900 px-4 text-sm font-medium text-white shadow-lg transition hover:bg-slate-800 focus:outline-none focus:ring-2 focus:ring-slate-900 focus:ring-offset-2"
    >
        <svg
            className='h-5 w-5 shrink-0'
            viewBox='0 0 24 24'
            fill='none'
            stroke='currentColor'
            strokeWidth={1.8}
            aria-hidden="true"
        >
            <path
                strokeLinecap="round"
                strokeLinejoin="round"
                d="M8 10h8M8 14h5m-9 6 2.5-2.5H18a2 2 0 0 0 2-2V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v11a2 2 0 0 0 2 2Z"
            />
        </svg>
        <span className='hidden sm:inline'>{isOpen ? 'Tutup AI' : 'Chat AI'}</span>
        {activeTag && !isOpen && (
            <span className='h-2.5 w-2.5 rounded-full bg-sky-400 ring-2 ring-slate-900'/>
        )}
    </button>
        </>
    );
}
