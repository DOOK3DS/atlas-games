use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Console {
    pub id: String,
    pub nome: String,
    pub extensoes: Vec<String>,
    pub core: String,
    pub bios: Vec<BiosRequisito>,
    pub jogadores_max: u8,
    pub acessorios: Vec<String>,
    pub tipo_midia: TipoMidia,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TipoMidia {
    CartuchoHorizontal,
    CartuchoVertical,
    JewelCase,
    DVDCase,
    XboxCase,
    UMD,
    DigitalCard,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BiosRequisito {
    pub nome: String,
    pub md5: String,
    pub regiao: Option<String>,
    pub obrigatorio: bool,
}