<?php
set_error_handler(function () {
    unset($GLOBALS['c']);
});
$c -= 1; // refused here
var_dump($c);
