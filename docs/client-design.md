Step 1: Requirements & Constraints (The Frontend Edition)
Functional: View a list of tasks, create a task, mark done, edit, delete, filter by status.

Non-Functional:

Optimistic UI (when I click "done", it should update instantly, not wait for the server).

Fast navigation (no full page reloads).

Graceful error handling (if the backend is down, show a toast, don't crash).

Data freshness (if I update a task on my phone, my laptop shouldn't show stale data forever).

Constraints: We have a Rust/Axum REST API running on localhost:3000. The frontend will run on localhost:5173 (Vite default). This means we have a Cross-Origin Resource Sharing (CORS) problem to solve.

Step 2: Rendering Strategy (The Frontend HLD)
Since we chose SvelteKit, we have to choose a rendering strategy:

SPA (Single Page App): SvelteKit compiles to static HTML/JS. The browser fetches the JS, then fetches data from Axum. (Easy, but slower initial load).

SSR (Server-Side Rendering): SvelteKit runs a Node.js server that pre-renders pages before sending them to the browser.

Wait, if Axum is our backend, do we want a Node.js server in production just to serve Svelte? Usually, no. We want to build Svelte as static files (SPA) and have Axum serve them (Single Binary deployment).

Decision: We will design it as an SPA that communicates with Axum. This keeps our deployment simple (one Rust binary).

Step 3: Data Fetching & State Management (The Core of Frontend Design)
Where does the state live? In frontend design, we split state into two buckets:

UI State: (e.g., "Is the modal open?", "Which tab is active?"). This lives in Svelte $state.

Server State: (The tasks themselves). This lives on the Rust backend.

We need a Data Fetching Layer. How do we handle Server State?

Option A (Basic): Every component calls fetch('/api/v1/tasks') in onMount. (Bad: duplication, no shared cache).

Option B (SvelteKit load functions): SvelteKit fetches data before the route loads. (Good for SSR, but we are doing SPA).

Option C (Centralized Store): We create a taskStore.svelte.ts that holds the tasks. When one component fetches tasks, the whole app updates. (Great for reactive apps).

Decision: We will use a Centralized Svelte Store ($state runes). This acts as our "frontend cache" (like Redis for the backend).

Step 4: Component Architecture (The Frontend LLD)
We divide the UI into layers so components don't become 500-line monsters:

Pages/Routes: / (Dashboard).

Feature Components: TaskList.svelte, TaskItem.svelte, CreateTaskForm.svelte.

Layout/UI Components: Button.svelte, Input.svelte, Modal.svelte.

API Layer: api.ts (the only file that knows about http://localhost:3000).