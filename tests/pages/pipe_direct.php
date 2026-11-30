<?php
class P { function i($x) { return new stdClass; } static function s($x) { return new stdClass; } }
function f($x) { return new stdClass; }
function say($l, $v) { echo "[$l]"; return $v; }
$p = new P;
$o = 7 |> $p->i(...); var_dump(spl_object_id($o)); unset($o);
$o = 7 |> P::s(...); var_dump(spl_object_id($o)); unset($o);
$o = 7 |> f(...); var_dump(spl_object_id($o)); unset($o);
$o = 7 |> $p->i(...); var_dump(spl_object_id($o)); unset($o);
$o = say('L', 7) |> say('R', $p)->i(...); echo "\n";
function t(int $x) { return $x; }
class Q { function m(int $x) { return $x; } }
try { "a" |> (new Q)->m(...); } catch (TypeError $e) { echo $e->getTraceAsString(), "\n"; }
try { "a" |> t(...); } catch (TypeError $e) { echo $e->getTraceAsString(), "\n"; }
try { "a" |> 't'; } catch (TypeError $e) { echo $e->getTraceAsString(), "\n"; }
try { "a" |> [new Q, 'm']; } catch (TypeError $e) { echo $e->getTraceAsString(), "\n"; }
