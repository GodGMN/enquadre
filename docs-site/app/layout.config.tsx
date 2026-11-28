import type { BaseLayoutProps } from 'fumadocs-ui/layouts/shared';

export const baseOptions: BaseLayoutProps = {
  nav: {
    url: '/',
    title: (
      <span className="inline-flex items-center gap-2 font-semibold">
        <img src="/enquadre-icon.png" alt="" width={24} height={24} className="size-6 rounded-md" />
        enquadre
      </span>
    ),
  },
  githubUrl: 'https://github.com/Microck/enquadre',
};
