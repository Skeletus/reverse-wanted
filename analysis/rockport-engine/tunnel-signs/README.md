# Carteles duplicados en los túneles de Rockport

En los 605 sectores del mapa se encontraron siete paneles que invadían dos túneles. El recuento usa un marco por panel. Los textos y las flechas se cargan por separado. Las posiciones son los centros aproximados de los marcos en coordenadas X, Y, Z del editor.

| Túnel | Sector / escena | Destino del panel | Centro del marco (m) | Piezas de la copia |
|---|---|---|---|---|
| Colonial | 958 / 918 | Rosewood College | 1704.2, 150.6, −1887.5 | 36, 42, 46 |
| Colonial | 958 / 918 | Downtown Rockport y Masterson Naval Shipyard | 1711.3, 149.7, −1886.8 | 33, 38, 40, 45 |
| College Highway | 417 / 417 | Rosewood | 1550.7, 113.4, −891.9 | 74, 76, 90 |
| College Highway | 417 / 417 | Downtown Rockport, parcialmente dentro de la pared | 1552.7, 113.4, −884.3 | 72, 85, 88 |
| College Highway | 460 / 420 | Rosewood | 1672.1, 106.3, −916.7 | 85, 92, 99 |
| College Highway | 460 / 420 | Highway 201 East | 1673.6, 106.3, −905.3 | 88, 95, 109 |
| College Highway | 219 / 219 | Rosewood, parcialmente dentro de la pared | 1742.8, 113.7, −946.8 | 152, 159, 164 |

## Comparación

Cada par se capturó con el motor a 1280 × 720 y la misma matriz de cámara. La primera fila muestra el lugar de la captura original.

![Los cuatro puntos antes y después](antes-despues.png)

Los letreros de City Connector sobre el túnel de Colonial conservan sus textos, flechas, marcos y soportes.

![Comprobación de la señalización exterior](exterior.png)

## Alcance de la corrección

El [cargador de sectores](../../../crates/rockport-assets/src/sector.rs) ahora consulta la [visibilidad de cada instancia](../../../crates/nfsmw-formats/src/scenery.rs) con la máscara de jugador `0x12` para las familias de señalización direccional `XS_FWY_`, `XS_RW_`, `XS_RP_`, `XS_GP_` y `XS_PC_`. Esto permite conservar el panel superior aunque comparta modelo con la copia inferior. La vista individual del catálogo mantiene el acceso a ambas instancias.

Al comparar el inventario de dibujo de los 605 sectores, el cambio excluyó 1.486 piezas auxiliares en 161 sectores, incluidas las 22 de los siete paneles. Se conservaron las 1.591 piezas de esas familias marcadas como visibles para el jugador. El resto de las filas del inventario coincidió. El editor descargó el sector 958 al visitar el 749 y volvió a cargarlo sin los carteles del túnel.

Con `NFS_MW_ROOT` apuntando a la instalación original, estas pruebas verifican el filtro y las dos versiones de cada pieza de los siete paneles.

```powershell
cargo test --offline -p rockport-assets --lib direction_signs_use_the_placement_view_flags
cargo test --offline -p rockport-assets --lib colonial_and_college_highway_keep_only_the_overhead_signs -- --ignored
```
