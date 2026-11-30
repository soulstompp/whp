<?php
// A handler that throws makes the message a throw from the code that raised it.
function h($no, $str, $file, $line) { throw new ErrorException($str, 0, $no, $file, $line); }
set_error_handler('h');
try { $x = $u1; echo "not reached\n"; } catch (ErrorException $e) { echo "caught ", $e->getMessage(), " sev=", $e->getSeverity(), " line=", $e->getLine(), "\n"; }
function f() { return $u2 . "x"; }
try { echo f(); } catch (ErrorException $e) { echo "caught ", $e->getMessage(), " line=", $e->getLine(), "\n"; }
try { trigger_error("tw", E_USER_WARNING); echo "not reached\n"; } catch (ErrorException $e) { echo "caught ", $e->getMessage(), " sev=", $e->getSeverity(), "\n"; }
var_dump(get_error_handler());
$x = "kept";
try { $x = $u3; } catch (ErrorException $e) { echo "x is ", $x, "\n"; }
echo "end\n";
$x = $u4;
