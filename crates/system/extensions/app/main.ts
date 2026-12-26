import './platform/globals.ts';
import { followPorts } from './desktop/services/ports.ts';
import { desktop } from './desktop/host.ts';
import { ready } from './desktop/state.ts';
import { onDesktopCrash } from './desktop/visuals/updates.ts';
import { startHome } from './desktop/home/index.ts';
import { ExtensionManager } from './runtime/manager.ts';
import { serveExtensions } from './service/service.ts';

const manager = new ExtensionManager(desktop, ready.promise);
followPorts(manager);
onDesktopCrash(drawing => manager.desktopCrashed(drawing));
serveExtensions(manager);
void ready.promise.then(startHome);
