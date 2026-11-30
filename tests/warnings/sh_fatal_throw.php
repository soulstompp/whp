<?php
class D { function __destruct() { echo "dtor\n"; } }
$d = new D;
register_shutdown_function(function () { echo "shut 1\n"; throw new Exception('in shut'); });
register_shutdown_function(function () { echo "shut 2\n"; });
trigger_error('custom', E_USER_ERROR);
