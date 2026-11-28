import Link from 'next/link';
import { HomeLayout } from 'fumadocs-ui/layouts/home';
import { baseOptions } from '@/app/layout.config';

const features = [
  {
    title: 'Snap or drag',
    href: '/docs/capture/',
    description: 'Click the window or pane under the pointer, or drag any region with a magnifier for pixel-exact edges.',
  },
  {
    title: 'Copy without the bar',
    href: '/docs/quick-actions/',
    description: 'Quick copy and quick save act the moment you let go of the mouse, on your main shortcut or a key of their own.',
  },
  {
    title: 'Mark it up',
    href: '/docs/editor/',
    description: 'Arrows, text, redaction, crop, numbered steps, a spotlight and a background frame. Copy the text with the system OCR.',
  },
  {
    title: 'Your own upload',
    href: '/docs/after-capture/',
    description: 'Run a command after every capture. If it prints a link, Enquadre copies the link instead of the image.',
  },
];

export default function Home() {
  return (
    <HomeLayout {...baseOptions} links={[{ text: 'Docs', url: '/docs/' }]}>
      <main className="mx-auto w-full max-w-4xl px-6 pb-20 pt-16 sm:pt-24">
        <h1 className="flex items-center gap-4 text-4xl font-semibold">
          <img src="/enquadre-icon.png" alt="" width={56} height={56} className="size-14 rounded-xl" />
          enquadre
        </h1>
        <p className="mt-6 text-xl text-fd-foreground">A lightweight screenshot tool for Windows, macOS and Linux.</p>
        <p className="mt-2 text-fd-muted-foreground">
          It lives in your tray, runs offline, and opens the capture screen in under 100 ms.
        </p>
        <div className="mt-8 flex flex-wrap items-center gap-x-6 gap-y-3">
          <a
            href="https://github.com/Microck/enquadre/releases/latest"
            className="rounded-lg bg-fd-primary px-4 py-2 font-medium text-fd-primary-foreground"
          >
            Download
          </a>
          <Link href="/docs/" className="font-medium text-fd-primary underline underline-offset-4">
            Read the docs
          </Link>
        </div>
        <div className="mt-16 grid gap-x-10 gap-y-8 border-t pt-8 sm:grid-cols-2">
          {features.map(({ title, href, description }) => (
            <section key={href}>
              <h2 className="font-semibold">
                <Link href={href} className="hover:text-fd-primary hover:underline">{title}</Link>
              </h2>
              <p className="mt-2 text-fd-muted-foreground">{description}</p>
            </section>
          ))}
        </div>
      </main>
    </HomeLayout>
  );
}
