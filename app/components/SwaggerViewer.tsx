'use client';

import dynamic from 'next/dynamic';
import 'swagger-ui-react/swagger-ui.css';

const SwaggerUI = dynamic(() => import('swagger-ui-react'), {
    ssr: false,
    loading: () => <div className="p-8 text-gray-500">Loading API documentation...</div>,
});

export default function SwaggerViewer({ spec }: { spec: Record<string, unknown> })
{
    return <SwaggerUI spec={spec} />;
}
