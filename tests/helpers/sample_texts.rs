//! Texts of other tools, one of each kind.

use yuragi::features::editor::TextKind;

pub const FLOW: &str = "flowchart TD
    A([Llega un pedido]) --> B{¿Hay en el almacén?}
    B -->|Sí| C[Empacar]
    B -->|No| D[Pedir más]
    D --> E[(Proveedores)]
    E -.-> B
    subgraph Envío
        C --> F[/Etiqueta/]
        F ==> G((Listo))
    end";

pub const CLASSES: &str = "classDiagram
    class Animal {
        <<interface>>
        +String nombre
        +comer()
    }
    class Perro {
        -int edad
        +ladrar() bool
    }
    Animal <|-- Perro
    Animal <|-- Gato
    Perro \"1\" *-- \"0..*\" Pulga : tiene
    Gato ..> Caja : usa";

pub const SEQUENCE: &str = "sequenceDiagram
    actor A as Ana
    participant T as Tienda
    participant B as Banco
    A->>T: Quiero comprar
    T->>B: ¿Tiene saldo?
    Note over T,B: Con clave
    alt sí tiene
        B-->>T: Sí
        T->>T: Empacar
        T-->>A: Va en camino
    else no tiene
        B--xT: No
    end";

pub const STATES: &str = "stateDiagram-v2
    [*] --> Cerrada
    Cerrada --> Abierta : empujar
    Abierta --> Cerrada : jalar
    Abierta --> Alarma
    state Alarma {
        [*] --> Sonando
        Sonando --> Callada
    }
    Alarma --> [*]";

pub const ENTITIES: &str = "erDiagram
    CLIENTE ||--o{ PEDIDO : hace
    CLIENTE {
        string nombre
        string correo
    }
    PEDIDO {
        int numero PK
        date dia
    }
    PEDIDO ||--|{ RENGLON : tiene
    RENGLON {
        string producto
        int piezas
    }";

pub const SQL: &str = "-- La tienda
CREATE TABLE clientes (
    id INTEGER PRIMARY KEY,
    nombre VARCHAR(80) NOT NULL
);
CREATE TABLE IF NOT EXISTS tienda.pedidos (
    id INTEGER,
    cliente INTEGER REFERENCES clientes(id),
    total DECIMAL(10, 2) DEFAULT 0, /* con
    impuestos */
    PRIMARY KEY (id)
);
CREATE TABLE renglones (
    `pedido` INTEGER,
    producto TEXT
);
ALTER TABLE renglones ADD FOREIGN KEY (pedido) REFERENCES pedidos (id);";

pub const STEPS: &str = "@startuml
start
:Despertar;
if (¿Llueve?) then (sí)
  :Llevar paraguas;
else (no)
  :Llevar lentes;
endif
:Salir;
stop
@enduml";

pub const LIST: &str = "- Yuragi
  - Dibujar
    - Formas
    - Conectores
    - Chips
  - Animar
    - Curvas
    - Línea de tiempo
  - Programar
    - Bloques
    - Señales
  - Compartir";

pub const SHEET: &str = "nombre,puesto,jefe
Eva,Directora,
Luis,Ventas,Eva
Ana,Compras,Eva
Leo,Reparto,Luis";

pub const ALL: [(TextKind, &str); 9] = [
    (TextKind::Flow, FLOW),
    (TextKind::Class, CLASSES),
    (TextKind::Sequence, SEQUENCE),
    (TextKind::State, STATES),
    (TextKind::Entity, ENTITIES),
    (TextKind::Sql, SQL),
    (TextKind::Plant, STEPS),
    (TextKind::List, LIST),
    (TextKind::Sheet, SHEET),
];

/// A file of draw.io with two pages, one of them packed.
pub const DRAWIO: &str = include_str!("../samples/process.drawio");
