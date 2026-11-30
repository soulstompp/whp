<?php
// A built-in that warns inside its call, under an error handler that throws: the trace shows
// the handler called from inside the built-in, and the built-in's own call beside it, with the
// arguments it was given; a call PHP compiles as an instruction of its own (a cast, a sprintf()
// of %s and %d alone) shows no call; one a built-in calls back shows no line, and the built-in
// calling it after it.
set_error_handler(function ($no, $msg, $file, $line) { throw new Exception("h: $msg"); });
function f($a) { return implode(",", $a); }
try { f([1, [2]]); } catch (Exception $e) { echo $e, "\n"; }
try { array_fill_keys([[1]], 0); } catch (Exception $e) { echo $e, "\n"; }
function t($f) {
    try { $f(); echo "no throw\n"; } catch (Exception $e) {
        echo $e->getMessage(), " @", $e->getLine(), "\n";
        foreach ($e->getTrace() as $n => $fr) {
            echo "  ", $n, ": ", $fr['function'], " ", $fr['line'] ?? "-", " ";
            echo json_encode($n == 0 ? array_slice($fr['args'], 0, 2) : $fr['args'] ?? null), "\n";
        }
    }
}
t(fn() => implode([[1]]));
t(fn() => str_repeat("a", 1.5));
t(fn() => chr(1.5));
t(fn() => intdiv(1, 1.5));
t(fn() => substr("abc", 1.5));
t(fn() => str_pad("a", 2.5));
t(fn() => str_replace([[1]], "x", "y"));
t(fn() => join(",", [[1]]));
t(fn() => strval([1]));
t(fn() => \strval([1]));
t(fn() => strval(...[[1]]));
t(fn() => array_map('strval', [[1]]));
t(fn() => array_map('implode', [[[1]]]));
t(fn() => sprintf("%s", [1]));
t(fn() => sprintf("%s%%", [1]));
t(fn() => sprintf("x%sy%d", [1], 2));
t(fn() => sprintf("%5s", [1]));
t(fn() => sprintf("%s", [1], 2));
t(fn() => sprintf('%1$s', [1]));
t(fn() => sprintf("%d", 1.5));
t(function () { $f = "%s"; return sprintf($f, [1]); });
t(fn() => printf("%s|", [1]));
echo "\n";
set_error_handler(function ($no, $msg) { echo "[h: $msg]"; return true; });
echo implode(",", [[1], [2]]), "\n";
echo str_repeat("ab", 2.5), "\n";
echo "end\n";
