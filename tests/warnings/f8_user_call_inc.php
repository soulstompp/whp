<?php
// An included page's call_user_func() across lines naming a function by a string: one the page
// declares above it, or one of PHP's, PHP finds as it compiles the page, and calls on the call's
// own line; one it declares below, on the line it finds it on.
include 'inc/f8_user_call.php';
echo "end\n";
