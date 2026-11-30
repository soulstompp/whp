<?php
ini_set('display_errors', '0');
register_shutdown_function(function () { echo "shut\n"; });
trigger_error('custom', E_USER_ERROR);
