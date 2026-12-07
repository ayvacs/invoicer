import fs from 'node:fs';
import path from 'node:path';
import { load } from 'js-yaml';
import SwaggerViewer from './components/SwaggerViewer';

export default function ApiDocsPage()
{
    const filePath = path.join(process.cwd(), 'public', 'openapi.yaml');
    const fileContents = fs.readFileSync(filePath, 'utf8');
    const spec = load(fileContents) as Record<string, unknown>;

    return (
        <main className="min-h-screen bg-white">
            <SwaggerViewer spec={spec} />
        </main>
    );
}
