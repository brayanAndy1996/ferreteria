import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { PantallaEstado } from './pantallas/PantallaEstado';

const consultas = new QueryClient();

export function App() {
  return (
    <QueryClientProvider client={consultas}>
      <PantallaEstado />
    </QueryClientProvider>
  );
}
