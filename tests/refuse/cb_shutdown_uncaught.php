<?php
register_shutdown_function(function () { echo "sd\n"; });
throw new Exception("main");
