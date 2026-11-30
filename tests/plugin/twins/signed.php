<?php require __DIR__ . '/plugin.php';
// A page's class declaring a plugin's methods again, with signatures that fit the plugin's: a
// parameter added with a default, a return type kept or narrowed, an untyped parameter that
// takes more, a static method's `static` kept; each reaching the plugin's through parent::.
use WhpTest\Shelf;
use WhpTest\TallShelf;
class Fancy extends Shelf {
    public function put(string $item, int $times = 1): int {
        $n = 0;
        for ($i = 0; $i < $times; $i++) {
            $n = parent::put(strtoupper($item));
        }
        return $n;
    }
    public function items(): array {
        return array_reverse(parent::items());
    }
    public function kind($loud = false): string {
        return $loud ? 'FANCY' : 'fancy ' . parent::kind();
    }
    public static function open(string $kind, string $note = ''): static {
        echo "opening $kind$note\n";
        return parent::open($kind);
    }
}
class Taller extends TallShelf {
    public function height(): int {
        return parent::height() * 10;
    }
}
$f = new Fancy();
echo $f->put('a'), ' ', $f->put('b', 2), ' ', implode(',', $f->items()), "\n";
echo $f->kind(), ' ', $f->kind(true), "\n";
$o = Fancy::open('plain', '!');
echo get_class($o), ' ', $o->put('c'), ' ', implode(',', $o->items()), "\n";
$t = Taller::open('tall');
echo get_class($t), ' ', $t->put('d'), ' ', $t->height(), "\n";
var_dump(method_exists($f, 'put'), get_parent_class($f));
echo "end\n";
