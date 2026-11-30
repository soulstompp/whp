<?php
// Under zend.exception_ignore_args, a handler's throw for a null shows no arguments, the
// built-in's call still beside it where PHP gives it a frame.
function ht($n, $s, $f, $l) { throw new Exception("t"); }
set_error_handler('ht');
try { str_contains(null, "a"); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
try { strlen(null); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
str_contains("a", null);
