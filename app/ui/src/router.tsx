import {
  Outlet,
  createRootRoute,
  createRoute,
  createRouter,
  redirect,
} from '@tanstack/react-router';
import { SobreScreen } from '@/screens/sobre/SobreScreen';

const rootRoute = createRootRoute({
  component: () => <Outlet />,
});

const indexRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/',
  beforeLoad: () => {
    throw redirect({ to: '/sobre' });
  },
});

const sobreRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/sobre',
  component: SobreScreen,
});

const routeTree = rootRoute.addChildren([indexRoute, sobreRoute]);

export const router = createRouter({ routeTree });

declare module '@tanstack/react-router' {
  interface Register {
    router: typeof router;
  }
}
