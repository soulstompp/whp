<?php
set_exception_handler(function ($e) { echo "h:", $e->getMessage(), "\n"; try { throw new Exception("t"); } catch (Exception $x) { echo $x->getTraceAsString(), "\n"; } });
register_shutdown_function(function () { throw new Exception("sd1"); });
register_shutdown_function(function () { echo "sd2\n"; });
throw new Exception("main");
