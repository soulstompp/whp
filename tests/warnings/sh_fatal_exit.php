<?php
register_shutdown_function(function () { echo "shut 1\n"; exit(3); });
register_shutdown_function(function () { echo "shut 2\n"; });
trigger_error('custom', E_USER_ERROR);
