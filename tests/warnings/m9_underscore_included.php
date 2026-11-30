<?php
set_error_handler(function ($n, $s, $f, $l) {
    echo "handler: $n $s $l\n";
    return true;
});
echo "before\n";
include 'inc/m9_underscore.php';
var_dump(error_get_last());
