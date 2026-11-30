<?php
include __DIR__ . '/inc/f9_battery.php';
f9_shutdown();
class F9A { function f(int $x) {} }
if (true) {
    class F9B extends F9A { function f(string $x) {} }
}
