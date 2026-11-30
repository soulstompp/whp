<?php
// A handler that throws for the deprecation of a null a built-in is passed: the built-in does not
// run, and the trace shows the built-in's own call where PHP gives it a frame.
function h($n, $s, $f, $l) { echo "h $s\n"; throw new Exception("from h"); }
set_error_handler('h');
function r() { echo "r ran\n"; return null; }
try { echo strlen(null), "\n"; echo "after\n"; } catch (Exception $e) { echo "caught ", $e->getMessage(), " line ", $e->getLine(), "\n", $e->getTraceAsString(), "\n"; }
try { var_dump(str_contains(null, r())); } catch (Exception $e) { echo "caught2\n", $e->getTraceAsString(), "\n"; }
function f($x) { return strtoupper($x); }
try { f(null); } catch (Exception $e) { echo "caught3\n", $e->getTraceAsString(), "\n"; }
$v = "kept";
try { $v = strlen(null); } catch (Exception $e) { echo "v ", $v, "\n"; }
try { echo str_repeat("x", 3) . strlen(null) . "never\n"; } catch (Exception $e) { echo "caught4\n"; }
function g() { try { return strlen(null); } finally { echo "finally\n"; } }
try { g(); } catch (Exception $e) { echo "caught5 ", $e->getTraceAsString(), "\n"; }
try { str_contains(
  null,
  "a"
  ); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
echo "end\n";
echo strlen(null);
echo "never\n";
