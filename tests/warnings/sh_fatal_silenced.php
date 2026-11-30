<?php
register_shutdown_function(function () { echo "shut\n"; echo $nope; $e = error_get_last(); echo $e['message'], "\n"; });
@trigger_error('quiet', E_USER_ERROR);
