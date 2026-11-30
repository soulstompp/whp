<?php
// An error handler that throws, called for what trigger_error() raised: the trace shows the
// handler called from inside trigger_error(), and trigger_error()'s own call beside it.
set_error_handler(function ($no, $msg, $file, $line) { throw new Exception("h: $msg"); });
function f($a) { trigger_error("boom $a", E_USER_WARNING); }
try { f(1); } catch (Exception $e) { echo $e, "\n"; }
try { trigger_error("top"); } catch (Exception $e) { echo $e, "\n"; }
try { user_error("ue", E_USER_NOTICE); } catch (Exception $e) { echo $e, "\n"; }
function g() { echo $undefined; }
try { g(); } catch (Exception $e) { echo $e, "\n"; }
try { array_map(fn($x) => trigger_error("in map $x"), [7]); } catch (Exception $e) { echo $e, "\n"; }
class H { static function h($no, $msg) { throw new RuntimeException("H: $msg"); } }
set_error_handler([H::class, 'h']);
try { f(2); } catch (Exception $e) { echo $e, "\n"; }
function hh($no, $msg) { throw new LogicException("hh: $msg"); }
set_error_handler('hh');
try { f(3); } catch (Exception $e) { echo $e, "\n"; }
foreach ([[42, E_USER_DEPRECATED], [4.5, "512"], [true, 512]] as $given) {
    try { trigger_error(...$given); } catch (Exception $e) {
        foreach ($e->getTrace() as $n => $frame) {
            $args = $frame['args'] ?? [];
            echo $n, ": ", $frame['function'], " ", $frame['line'] ?? "-", " ";
            var_dump($frame['function'] == 'hh' ? array_slice($args, 0, 2) : $args);
        }
    }
}
set_error_handler(function ($no, $msg) { echo "taken: $msg\n"; return true; });
trigger_error("quiet");
echo "end\n";
