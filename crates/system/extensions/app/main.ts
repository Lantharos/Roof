import './platform/globals.ts';
import { desktop } from './desktop/host.ts';
import { ready } from './desktop/state.ts';
import { ExtensionManager } from './runtime/manager.ts';
import { serveExtensions } from './service/service.ts';

serveExtensions(new ExtensionManager(desktop, ready.promise));
