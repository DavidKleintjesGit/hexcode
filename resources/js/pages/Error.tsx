import AppLayout from '@/layouts/AppLayout';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <AppLayout title={String(error.status)}>
            <div className="flex min-h-[70vh] items-center justify-center">
                <div className="flex items-center gap-4 text-muted">
                    <span className="border-r border-line pr-4 font-serif text-2xl font-semibold text-ink">
                        {error.status}
                    </span>
                    <p className="text-sm">{error.message}</p>
                </div>
            </div>
        </AppLayout>
    );
}
