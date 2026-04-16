<?php

declare(strict_types=1);

namespace {
    $data = file_get_contents(__DIR__ . '/output/array.igbinary');
    $result = igbinary_unserialize($data);
    var_dump($result);

    $data = file_get_contents(__DIR__ . '/output/object.igbinary');
    $result = igbinary_unserialize($data);
    var_dump($result);
}

namespace App\Model {
    class User {
        public function __construct(
            public int $id,
            public string $name,
            public bool $active,
        ) {}
    }
}
