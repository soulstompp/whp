<?php
class D { function __destruct() { echo "dtor\n"; } }
register_shutdown_function(function () { echo "shut 1\n"; $GLOBALS['x'] = new D; exit("bye\n"); });
trigger_error('custom', E_USER_ERROR);
