<?php
// One of PHP's own functions as the error handler.
echo "a\n";
set_error_handler('printf');
$x = $u;
