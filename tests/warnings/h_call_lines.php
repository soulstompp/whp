<?php
// A call spanning lines with an error handler: the handler is given the line PHP names, and a
// throwing handler's trace shows the call of its own only where the call is one; a call PHP
// runs as a call of its own that has warned of a variable not set throws with no frame of it.
function h($no, $str, $file, $line) { throw new ErrorException($str, 0, $no, $file, $line); }
function show($e) {
    echo get_class($e), ": ", $e->getMessage(), " line ", $e->getLine(), "\n";
    foreach ($e->getTrace() as $f) echo "  ", $f['function'], "@", $f['line'] ?? '-', "\n";
}
function u($x) { return $x; }
set_error_handler('h');
try { $r = in_array(
  1,
  $u1
); } catch (ErrorException $e) { show($e); }
try { $r = strlen(
  "a" .
  $u2
); } catch (ErrorException $e) { show($e); }
try { $r = implode(
  ",",
  $u3
); } catch (ErrorException $e) { show($e); }
try { $r = u(
  $u4
); } catch (ErrorException $e) { show($e); }
function inner() { return array_key_exists(
  "k",
  $u5
); }
try { inner(); } catch (ErrorException $e) { show($e); }
set_error_handler(function ($no, $str, $file, $line) { echo "handled ", $line, ": ", $str, "\n"; return true; });
try { $r = in_array(
  1,
  $u6
); } catch (TypeError $e) { show($e); }
$n = null;
try { $r = in_array(
  1,
  $n
); } catch (TypeError $e) { show($e); }
try { $r = implode(
  ",",
  $u7
); } catch (TypeError $e) { show($e); }
function deeper() { return implode(",", $u8); }
try { deeper(); } catch (TypeError $e) { show($e); }
try { $r = array_key_exists(
  "k",
  $u9
); } catch (TypeError $e) { show($e); }
$r = implode(
  ",",
  $u10
);
