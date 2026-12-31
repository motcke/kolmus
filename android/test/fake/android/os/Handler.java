package android.os; import java.util.*; import java.util.concurrent.*;
public class Handler { static final ScheduledExecutorService S = Executors.newSingleThreadScheduledExecutor(); final Map<Runnable, ScheduledFuture<?>> f = new ConcurrentHashMap<>();
  public Handler(Looper l) {} public boolean post(Runnable r) { S.execute(r); return true; }
  public boolean postDelayed(Runnable r, long ms) { f.put(r, S.schedule(r, ms, TimeUnit.MILLISECONDS)); return true; }
  public void removeCallbacks(Runnable r) { ScheduledFuture<?> x = f.remove(r); if (x != null) x.cancel(false); } }
