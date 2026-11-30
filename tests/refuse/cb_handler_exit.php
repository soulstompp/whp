<?php
set_exception_handler(function ($e) { echo "h ", $e->getMessage(), "\n"; exit(7); });
register_shutdown_function(function () { echo "sd\n"; });
throw new Exception("q");
