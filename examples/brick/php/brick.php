<?php
// The brick catalogue in plain PHP. Brick\Catalogue asks sql-composer's brick templates through
// PDO and Whp\Sqlc\prepare(), and gives each row as an object of its class, filled by
// PDO::FETCH_CLASS: each property is a column of the template's statement, in the statement's
// order, of the type the column's values take.
namespace Brick;

use PDO;

require_once __DIR__ . '/sqlc.php';

/** One line of a set's inventories, version by version: sets/select_set_parts.sqlc. */
final class SetPart
{
    public int $inventory_id;
    public int $version;
    public string $part_num;
    public int $color_id;
    public bool $is_spare;
    public string $part_status;
    public ?string $part_name;
    public ?string $category_name;
    public ?string $color_name;
    public ?string $color_rgb;
    public int $quantity;
}

/** A part whose name matches a search, best match first: parts/search_parts.sqlc. */
final class Part
{
    public string $part_num;
    public string $name;
    public float $rank;
    public string $marked;
}

/** A set in one of the given theme scopes, newest first: sets/select_sets_by_themes.sqlc. */
final class Set
{
    public string $set_num;
    public string $name;
    public ?int $year;
    public string $theme_name;
    public ?int $num_parts;
}

/** The catalogue on one connection. */
final class Catalogue
{
    public function __construct(private PDO $pdo)
    {
    }

    /**
     * Every line of every inventory of the set, version by version.
     *
     * @return list<SetPart>
     */
    public function set_parts(string $set_num): array
    {
        return $this->rows('sets/select_set_parts.sqlc', ['set_num' => $set_num], SetPart::class);
    }

    /**
     * The parts whose names hold every word of the search, best match first: at most $top.
     *
     * @return list<Part>
     */
    public function search_parts(string $words, int $top = 10): array
    {
        return $this->rows('parts/search_parts.sqlc', ['words' => $words, 'top' => $top], Part::class);
    }

    /**
     * The sets released in $min_year or later in any of the themes, each with every theme below
     * it: from one theme to twenty.
     *
     * @param list<int> $theme_ids
     * @return list<Set>
     */
    public function sets_by_themes(int $min_year, array $theme_ids): array
    {
        return $this->rows(
            'sets/select_sets_by_themes.sqlc',
            ['min_year' => $min_year, 'theme_ids' => $theme_ids],
            Set::class,
        );
    }

    /** The template's rows for $values, each an object of $class. */
    private function rows(string $template, array $values, string $class): array
    {
        $statement = \Whp\Sqlc\prepare($this->pdo, $template, $values);
        $statement->execute();
        return $statement->fetchAll(PDO::FETCH_CLASS, $class);
    }
}
