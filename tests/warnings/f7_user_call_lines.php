<?php
// call_user_func() and call_user_func_array() written across lines: PHP finds the callable on
// the line its compiling leaves, the call's own for a function it knows by name as it compiles
// the call, and makes the call on the line its arguments leave: in the message, the trace and
// error_get_last().
function f($a) { return $a; }
function g(int $a) { return $a; }
function t(...$a) { throw new Exception("t"); }
function w($a = 0) { trigger_error("w"); }
function show(Throwable $e) { echo get_class($e), " ", $e->getLine(), ": ", $e->getMessage(), "\n"; }
function trace(Throwable $e) { echo "  from line ", $e->getTrace()[0]['line'] ?? '-', "\n"; }
class O { static function s($a) { return $a; } function m($a) { return $a; } }
$o = new O;
$cb = 'f';
try { call_user_func(
  'f'
); } catch (Error $e) { show($e); }
try { call_user_func(
  'later'
); } catch (Error $e) { show($e); }
try { call_user_func(
  'strlen'
); } catch (Error $e) { show($e); }
try { call_user_func(
  '\f'
); } catch (Error $e) { show($e); }
try { call_user_func(
  'O::s'
); } catch (Error $e) { show($e); }
try { call_user_func(
  [$o, 'm']
); } catch (Error $e) { show($e); }
try { call_user_func(
  $cb
); } catch (Error $e) { show($e); }
try { call_user_func(
  function ($a) {}
); } catch (Error $e) { show($e); }
try { call_user_func(
  'g'
  ,
  "x"
  ); } catch (Error $e) { show($e); }
try { call_user_func(
  't'
  ,
  1
  ); } catch (Exception $e) { trace($e); }
try { call_user_func(
  'nope'
  ,
  1
  ); } catch (Error $e) { show($e); }
try { call_user_func(
  $cb
  ,
  1
  ,
  $u
); } catch (Error $e) { show($e); }
try { call_user_func_array(
  'g'
  ,
  ["x"]
  ); } catch (Error $e) { show($e); }
try { call_user_func_array(
  'nope'
  ,
  ["x"]
  ); } catch (Error $e) { show($e); }
try { call_user_func_array(
  't'
  ,
  [1]
  ); } catch (Exception $e) { trace($e); }
try { call_user_func_array(
  'f'
  ,
  []
); } catch (Error $e) { show($e); }
call_user_func(
  'w'
  ,
  1
  );
echo error_get_last()['line'], "\n";
function later($a) { return $a; }
echo "end\n";
