<?php
// A callable only the caller's class reaches, given to a Whp\ function: the twin checks it in its own
// namespace's function and throws, its built-ins' scope rule standing for an array in too.
require_once __DIR__ . '/../../php/whp.php';
use function Whp\{map, filter, take, array_map, array_filter};
function gen() { yield 1; yield 2; }
class P { protected function prot($x) { return $x + 100; } }
class T extends P {
    private function p($x) { return $x * 10; }
    private static function sp($x) { return $x * 20; }
    function run() {
        $cases = [
            'map private' => fn() => iterator_to_array([1, 2] |> map([$this, 'p'])),
            'map parent protected' => fn() => iterator_to_array([1, 2] |> map([$this, 'prot'])),
            'filter private' => fn() => iterator_to_array([1, 2] |> filter([$this, 'p'])),
            'array_map private gen' => fn() => iterator_to_array(array_map([$this, 'p'], gen())),
            'array_filter gen private' => fn() => iterator_to_array(array_filter(gen(), [$this, 'p'])),
            'array_map self static private' => fn() => array_map([self::class, 'sp'], [1, 2]),
            'array_map private array' => fn() => array_map([$this, 'p'], [1, 2]),
            'array_filter array private' => fn() => array_filter([1, 2], [$this, 'p']),
            'array_map self p' => fn() => array_map([self::class, 'p'], [1, 2]),
            'array_map string' => fn() => array_map('T::sp', [1, 2]),
            'map closure' => fn() => iterator_to_array([1, 2] |> map(fn($x) => $this->p($x))),
            'map fcc' => fn() => iterator_to_array([1, 2] |> map($this->p(...))),
        ];
        foreach ($cases as $name => $c) {
            try {
                $r = $c();
                echo $name, ': ', json_encode($r), "\n";
            } catch (TypeError $e) {
                echo $name, ': ', get_class($e), ': ', str_replace(substr(__DIR__, 0, -10), 'ROOT', $e->getMessage()), "\n";
                echo '  at ', str_replace(substr(__DIR__, 0, -10), 'ROOT', $e->getFile()), ':', $e->getLine(), "\n";
                echo '  ', str_replace(["\n", substr(__DIR__, 0, -10)], ["\n  ", 'ROOT'], $e->getTraceAsString()), "\n";
            }
        }
    }
}
(new T)->run();
