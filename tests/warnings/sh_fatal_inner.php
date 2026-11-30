<?php
register_shutdown_function(function () { echo "shut 1\n"; trigger_error('again', E_USER_ERROR); });
register_shutdown_function(function () { echo "shut 2\n"; });
echo "end\n";
