<?php
function h1($e) { echo "h1 "; }
function h2($e) { echo "h2 "; }
var_dump(set_exception_handler('h1'));
var_dump(set_exception_handler('h2'));
var_dump(restore_exception_handler());
var_dump(set_exception_handler(null));
var_dump(restore_exception_handler());
var_dump(restore_exception_handler());
var_dump(restore_exception_handler());
throw new Exception("e");
