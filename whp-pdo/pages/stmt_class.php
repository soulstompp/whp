<?php
// PDO::ATTR_STATEMENT_CLASS: statements of a page's class extending PDOStatement, its
// queryString set before its constructor runs with the arguments given; what setAttribute(),
// the constructor's options and prepare()'s options take of it, with PHP's errors for the rest.
$p = new PDO('sqlite::memory:');
function d($label, $v) { echo "-- $label\n"; var_dump($v); }
function e($label, Throwable $t) { echo "-- $label\n", get_class($t), ': ', $t->getMessage(), "\n"; }
class St extends PDOStatement {
    public $tag = 'none';
    public $log = [];
    protected function __construct($tag = 'default') {
        $this->tag = $tag;
        $this->log[] = 'ctor ' . $this->queryString;
    }
    function first() { return $this->fetch(PDO::FETCH_NUM); }
}
class StPub extends PDOStatement { public function __construct() { } }
class StNone extends PDOStatement { public $x = 1; }
class NotSt { }
abstract class StAbs extends PDOStatement { }
class StThrows extends PDOStatement { protected function __construct() { throw new Exception('in the constructor'); } }
d('default', $p->getAttribute(PDO::ATTR_STATEMENT_CLASS));
d('set', $p->setAttribute(PDO::ATTR_STATEMENT_CLASS, ['St']));
d('get', $p->getAttribute(PDO::ATTR_STATEMENT_CLASS));
$s = $p->query('select 1 as a');
d('query', $s);
d('its class', [get_class($s), $s instanceof PDOStatement, $s->first()]);
d('prepare', $p->prepare('select 2 as b'));
d('with arguments', $p->setAttribute(PDO::ATTR_STATEMENT_CLASS, ['St', ['given']]));
d('get with them', $p->getAttribute(PDO::ATTR_STATEMENT_CLASS));
d('query with them', $p->query('select 1 as a'));
d('three entries', $p->setAttribute(PDO::ATTR_STATEMENT_CLASS, ['st', ['a'], 1]));
d('get, its name as declared', $p->getAttribute(PDO::ATTR_STATEMENT_CLASS));
d('a class with no constructor', $p->setAttribute(PDO::ATTR_STATEMENT_CLASS, ['StNone']));
d('query of it', $p->query('select 1'));
foreach (['public constructor' => ['StPub'], 'not a statement' => ['NotSt'], 'no class' => ['Nope'], 'a string' => 'St', 'empty' => [], 'arguments a string' => ['St', 'x'], 'arguments null' => ['St', null], 'keyed' => ['a' => 'St'], 'an int class' => [5], 'an int' => 5] as $label => $v) {
    try { $p->setAttribute(PDO::ATTR_STATEMENT_CLASS, $v); echo "taken\n"; } catch (Throwable $t) { e("set $label", $t); }
}
d('kept after those', $p->getAttribute(PDO::ATTR_STATEMENT_CLASS));
d('abstract', $p->setAttribute(PDO::ATTR_STATEMENT_CLASS, ['StAbs']));
try { $p->query('select 1'); } catch (Throwable $t) { e('query of an abstract class', $t); }
try { $p->prepare('select 1'); } catch (Throwable $t) { e('prepare of an abstract class', $t); }
$p->setAttribute(PDO::ATTR_STATEMENT_CLASS, ['StThrows']);
try { $p->query('select 1'); } catch (Throwable $t) { e('a constructor that throws', $t); }
d('back to PDOStatement', $p->setAttribute(PDO::ATTR_STATEMENT_CLASS, ['PDOStatement']));
d('get', $p->getAttribute(PDO::ATTR_STATEMENT_CLASS));
d('PDOStatement with arguments', $p->setAttribute(PDO::ATTR_STATEMENT_CLASS, ['PDOStatement', ['a']]));
try { $p->query('select 1'); } catch (Throwable $t) { e('query of it', $t); }
$p->setAttribute(PDO::ATTR_STATEMENT_CLASS, ['PDOStatement']);
$q = new PDO('sqlite::memory:', null, null, [PDO::ATTR_STATEMENT_CLASS => ['St', ['option']]]);
d('an option', [$q->getAttribute(PDO::ATTR_STATEMENT_CLASS), $q->query('select 1')]);
foreach (['not a statement' => ['NotSt'], 'public constructor' => ['StPub'], 'a string' => 'St'] as $label => $v) {
    try { new PDO('sqlite::memory:', null, null, [PDO::ATTR_STATEMENT_CLASS => $v]); } catch (Throwable $t) { e("an option, $label", $t); }
}
d('prepare given it', $p->prepare('select 1', [PDO::ATTR_STATEMENT_CLASS => ['St', ['prepared']]]));
d('the connection keeps its own', $p->getAttribute(PDO::ATTR_STATEMENT_CLASS));
foreach (['not a statement' => ['stdClass'], 'a string' => 'St'] as $label => $v) {
    try { $p->prepare('select 1', [PDO::ATTR_STATEMENT_CLASS => $v]); } catch (Throwable $t) { e("prepare given $label", $t); }
}
