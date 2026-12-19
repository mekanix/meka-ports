--- engenho/src/main.rs.orig
+++ engenho/src/main.rs
@@ -366,7 +366,8 @@
     let filter = || EnvFilter::try_new(&directives).unwrap_or_else(|_| EnvFilter::new("info"));
     let (log_layer, logs) = LogLayer::new();
     tracing_subscriber::registry()
-        .with(tracing_subscriber::fmt::layer().with_filter(filter()))
+        .with(tracing_subscriber::fmt::layer()
+            .with_ansi(std::env::var_os("NO_COLOR").is_none()).with_filter(filter()))
         .with(log_layer.with_filter(filter()))
         .init();
