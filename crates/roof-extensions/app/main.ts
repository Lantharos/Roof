import './platform/globals.ts';
import { serve, command } from './platform/native.ts';

serve((id, call) => command('answer', id, { error: `${call.method} isn't ready` }));
console.log('roof-extensions started');
