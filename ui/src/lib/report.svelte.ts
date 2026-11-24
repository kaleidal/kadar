class Problem {
  message = $state<string | null>(null);
}

export const problem = new Problem();

export async function report<T>(action: () => Promise<T>): Promise<T | undefined> {
  try {
    problem.message = null;
    return await action();
  } catch (error) {
    problem.message = error instanceof Error ? error.message : String(error);
  }
}
