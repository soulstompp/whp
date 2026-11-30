<?php
// PDO::connect() called on a page's class: on a class extending Pdo\Sqlite, an object of that
// class, its own constructor not run and its properties at their defaults; on one extending PDO
// alone, PHP's PDOException naming the driver's class.
class Lite extends Pdo\Sqlite {
    public $tag = 'default';
    function __construct() { $this->tag = 'constructed'; parent::__construct('sqlite::memory:'); }
    function one() { return $this->query('select 1')->fetchColumn(); }
}
class Deeper extends Lite { }
class Db extends PDO { }
$l = Lite::connect('sqlite::memory:');
var_dump(get_class($l), $l instanceof Pdo\Sqlite, $l instanceof PDO, $l->tag, $l->one());
var_dump($l->getAttribute(PDO::ATTR_DRIVER_NAME));
$d = Deeper::connect('sqlite::memory:', null, null, [PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_NUM]);
var_dump(get_class($d), $d->query('select 1 as a')->fetch());
$n = new Lite;
var_dump(get_class($n), $n->tag, $n->one());
try { Db::connect('sqlite::memory:'); } catch (PDOException $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
var_dump(get_class(PDO::connect('sqlite::memory:')), get_class(Pdo\Sqlite::connect('sqlite::memory:')));
try { Lite::connect('nope:x'); } catch (PDOException $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
