<?php
function g() { set_exception_handler(function ($e) { echo "h1:", $e->getMessage(), " ", count($e->getTrace()), "\n"; set_exception_handler(function ($e) { echo "h2:", $e->getMessage(), "\n"; }); throw new Exception("again"); }); throw new Exception("main"); }
g();
