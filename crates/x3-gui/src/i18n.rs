use std::env;

use x3_core::{AppLanguage, ButtonAction, ConnectionMode, KeyFireAction, PhysicalButton};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Pt,
    Es,
    Fr,
}

impl Lang {
    pub fn resolve(pref: AppLanguage) -> Self {
        match pref {
            AppLanguage::En => Self::En,
            AppLanguage::Pt => Self::Pt,
            AppLanguage::Es => Self::Es,
            AppLanguage::Fr => Self::Fr,
            AppLanguage::System => Self::detect_system(),
        }
    }

    fn detect_system() -> Self {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = env::var(var) {
                let lower = val.to_ascii_lowercase();
                if lower.starts_with("pt") {
                    return Self::Pt;
                } else if lower.starts_with("es") {
                    return Self::Es;
                } else if lower.starts_with("fr") {
                    return Self::Fr;
                } else if !lower.is_empty() && lower != "c" && lower != "posix" {
                    return Self::En;
                }
            }
        }
        Self::En
    }

    #[inline]
    pub fn pick(
        self,
        en: &'static str,
        pt: &'static str,
        es: &'static str,
        fr: &'static str,
    ) -> &'static str {
        match self {
            Self::En => en,
            Self::Pt => pt,
            Self::Es => es,
            Self::Fr => fr,
        }
    }

    pub fn tab_performance(self) -> &'static str {
        self.pick("Performance", "Desempenho", "Rendimiento", "Performances")
    }
    pub fn tab_buttons(self) -> &'static str {
        self.pick("Buttons", "Botões", "Botones", "Boutons")
    }
    pub fn tab_macros(self) -> &'static str {
        self.pick("Macros & Profiles", "Macros e Perfis", "Macros y Perfiles", "Macros et Profils")
    }
    pub fn tab_power(self) -> &'static str {
        self.pick("Power", "Energia", "Energía", "Alimentation")
    }
    pub fn tab_settings(self) -> &'static str {
        self.pick("Settings", "Opções", "Ajustes", "Paramètres")
    }

    pub fn apply(self) -> &'static str {
        self.pick("Apply", "Aplicar", "Aplicar", "Appliquer")
    }
    pub fn applying(self) -> &'static str {
        self.pick("Saving...", "Salvando...", "Guardando...", "Enregistrement...")
    }
    pub fn cancel_changes(self) -> &'static str {
        self.pick("Cancel", "Cancelar", "Cancelar", "Annuler")
    }
    pub fn unsaved_prompt(self) -> &'static str {
        self.pick(
            "You have unsaved changes. Apply now?",
            "Você tem alterações não salvas. Aplicar agora?",
            "Tienes cambios sin guardar. ¿Aplicar ahora?",
            "Modifications non enregistrées. Appliquer ?",
        )
    }
    pub fn toast_discarded(self) -> &'static str {
        self.pick(
            "Changes discarded",
            "Alterações descartadas",
            "Cambios descartados",
            "Modifications annulées",
        )
    }
    pub fn apply_tooltip(self) -> &'static str {
        self.pick(
            "Save changes to the mouse",
            "Salvar alterações no mouse",
            "Guardar cambios en el ratón",
            "Enregistrer sur la souris",
        )
    }
    pub fn reset_tooltip(self) -> &'static str {
        self.pick(
            "Restore default settings",
            "Restaurar configurações padrão",
            "Restaurar ajustes predeterminados",
            "Rétablir les réglages par défaut",
        )
    }
    pub fn reconnect(self) -> &'static str {
        self.pick("Reconnect", "Reconectar", "Reconectar", "Reconnecter")
    }
    pub fn disconnected(self) -> &'static str {
        self.pick("Disconnected", "Desconectado", "Desconectado", "Déconnecté")
    }
    pub fn banner_disconnected(self) -> &'static str {
        self.pick(
            "Mouse not found — connect cable or receiver",
            "Mouse não encontrado — conecte o cabo ou receptor",
            "Ratón no encontrado — conecta cable o receptor",
            "Souris introuvable — branchez câble ou récepteur",
        )
    }
    pub fn banner_sleeping(self) -> &'static str {
        self.pick(
            "Mouse is resting — move or click before saving",
            "Mouse em repouso — mova ou clique antes de salvar",
            "Ratón en reposo — muévelo antes de guardar",
            "Souris en veille — bougez-la avant d'enregistrer",
        )
    }
    pub fn sleeping_status(self) -> &'static str {
        self.pick("Wireless · Resting", "Sem fio · Em repouso", "Inalámbrico · En reposo", "Sans fil · En veille")
    }
    pub fn connected_label(self) -> &'static str {
        self.pick("Connected", "Conectado", "Conectado", "Connecté")
    }
    pub fn mode_label(self, mode: ConnectionMode) -> &'static str {
        match mode {
            ConnectionMode::Wired => self.pick("Wired", "Com fio", "Con cable", "Filaire"),
            ConnectionMode::Wireless24G => self.pick("Wireless", "Sem fio", "Inalámbrico", "Sans fil"),
        }
    }
    pub fn awake_word(self) -> &'static str {
        self.pick("Active", "Ativo", "Activo", "Actif")
    }
    pub fn sleeping_word(self) -> &'static str {
        self.pick("Resting", "Em repouso", "En reposo", "En veille")
    }
    pub fn battery_word(self) -> &'static str {
        self.pick("Battery", "Bateria", "Batería", "Batterie")
    }
    pub fn battery_charging(self) -> &'static str {
        self.pick(
            "Battery - Charging",
            "Bateria - Carregando",
            "Batería - Cargando",
            "Batterie - En charge",
        )
    }
    pub fn battery_sleeping(self) -> &'static str {
        self.pick(
            "Battery - Resting",
            "Bateria - Em repouso",
            "Batería - En reposo",
            "Batterie - En veille",
        )
    }
    pub fn battery_reading(self) -> &'static str {
        self.pick(
            "Battery - Checking...",
            "Bateria - Verificando...",
            "Batería - Comprobando...",
            "Batterie - Vérification...",
        )
    }
    pub fn tray_disconnected(self) -> &'static str {
        self.pick(
            "Attack Shark X3 - Disconnected",
            "Attack Shark X3 - Desconectado",
            "Attack Shark X3 - Desconectado",
            "Attack Shark X3 - Déconnecté",
        )
    }
    pub fn tray_open(self) -> &'static str {
        self.pick(
            "Open Attack Shark X3",
            "Abrir Attack Shark X3",
            "Abrir Attack Shark X3",
            "Ouvrir Attack Shark X3",
        )
    }
    pub fn tray_quit(self) -> &'static str {
        self.pick("Quit", "Sair", "Salir", "Quitter")
    }
    pub fn tray_profiles_menu(self) -> &'static str {
        self.pick("Profiles", "Perfis", "Perfiles", "Profils")
    }
    pub fn profiles_group(self) -> &'static str {
        self.pick("Profiles", "Perfis", "Perfiles", "Profils")
    }
    pub fn profiles_desc(self) -> &'static str {
        self.pick(
            "Save custom setups and switch from the tray",
            "Salve ajustes próprios e troque pela bandeja",
            "Guarda ajustes propios y cambia en la bandeja",
            "Créez vos réglages et changez dans la barre",
        )
    }
    pub fn profiles_help_tooltip(self) -> &'static str {
        self.pick("How profiles work", "Como usar os perfis", "Cómo usar los perfiles", "Comment utiliser les profils")
    }
    pub fn profiles_help_title(self) -> &'static str {
        self.pick("How to use Profiles", "Como usar os Perfis", "Cómo usar los Perfiles", "Comment utiliser les Profils")
    }
    pub fn profiles_help_body(self) -> &'static str {
        self.pick(
            "1. Create a profile by entering a name above.\n\
             2. Click the profile in the list to make it active.\n\
             3. Adjust speed, buttons, macros, and power, then click Apply.\n\
             4. Switch profiles anytime here or by right-clicking the tray icon.",
            "1. Crie um perfil digitando um nome acima.\n\
             2. Clique nele na lista para deixá-lo ativo antes de editar.\n\
             3. Ajuste velocidade, botões, macros e energia e clique em Aplicar.\n\
             4. Troque de perfil quando quiser aqui ou pelo botão direito na bandeja.",
            "1. Crea un perfil escribiendo un nombre arriba.\n\
             2. Haz clic en él en la lista para activarlo antes de editar.\n\
             3. Ajusta DPI, botones, macros y energía y pulsa Aplicar.\n\
             4. Cambia de perfil aquí o con clic derecho en la bandeja.",
            "1. Créez un profil en saisissant un nom ci-dessus.\n\
             2. Cliquez dessus dans la liste pour l'activer avant de modifier.\n\
             3. Réglez DPI, boutons, macros et énergie puis cliquez sur Appliquer.\n\
             4. Changez de profil ici ou par clic droit dans la barre.",
        )
    }
    pub fn new_profile_name(self) -> &'static str {
        self.pick("New Profile Name", "Nome do Novo Perfil", "Nombre del nuevo perfil", "Nom du nouveau profil")
    }
    pub fn create_profile_btn(self) -> &'static str {
        self.pick("Create Profile", "Criar Perfil", "Crear perfil", "Créer profil")
    }
    pub fn profile_active_badge(self) -> &'static str {
        self.pick("Active", "Ativo", "Activo", "Actif")
    }
    pub fn rename_action(self) -> &'static str {
        self.pick("Rename", "Renomear", "Renombrar", "Renommer")
    }
    pub fn rename_profile_title(self) -> &'static str {
        self.pick("Rename Profile", "Renomear Perfil", "Renombrar perfil", "Renommer le profil")
    }
    pub fn rename_profile_field(self) -> &'static str {
        self.pick("Profile Name", "Nome do Perfil", "Nombre del perfil", "Nom du profil")
    }
    pub fn save_btn(self) -> &'static str {
        self.pick("Save", "Salvar", "Guardar", "Enregistrer")
    }
    pub fn delete_profile_tooltip(self) -> &'static str {
        self.pick("Delete profile", "Excluir perfil", "Eliminar perfil", "Supprimer le profil")
    }
    pub fn toast_profile_switched(self) -> &'static str {
        self.pick("Active profile:", "Perfil ativo:", "Perfil activo:", "Profil actif :")
    }
    pub fn toast_profile_exists(self) -> &'static str {
        self.pick(
            "A profile with that name already exists",
            "Já existe um perfil com esse nome",
            "Ya existe un perfil con ese nombre",
            "Un profil porte déjà ce nom",
        )
    }
    pub fn toast_no_changes(self) -> &'static str {
        self.pick(
            "Already up to date",
            "Tudo já está atualizado",
            "Todo ya está actualizado",
            "Tout est déjà à jour",
        )
    }
    pub fn toast_applied_prefix(self) -> &'static str {
        self.pick(
            "Saved on mouse ·",
            "Salvo no mouse ·",
            "Guardado en el ratón ·",
            "Enregistré ·",
        )
    }
    pub fn toast_connected_via(self) -> &'static str {
        self.pick("Connected ·", "Conectado ·", "Conectado ·", "Connecté ·")
    }
    pub fn toast_no_device_saved_local(self) -> &'static str {
        self.pick(
            "Mouse disconnected — saved locally",
            "Mouse desconectado — salvo no computador",
            "Ratón desconectado — guardado localmente",
            "Souris absente — enregistré localement",
        )
    }
    pub fn toast_reset(self) -> &'static str {
        self.pick(
            "Defaults restored — click Apply to save",
            "Padrões restaurados — clique em Aplicar",
            "Valores restaurados — pulsa Aplicar",
            "Réglages rétablis — cliquez sur Appliquer",
        )
    }

    pub fn perf_sensor_group(self) -> &'static str {
        self.pick("Movement & Clicks", "Movimento e Cliques", "Movimiento y clics", "Mouvement et clics")
    }
    pub fn perf_sensor_desc(self) -> &'static str {
        self.pick(
            "Adjust cursor accuracy, speed, and click feel",
            "Ajuste a precisão, fluidez e resposta dos cliques",
            "Ajusta la precisión, fluidez y respuesta del clic",
            "Réglez précision, fluidité et réponse des clics",
        )
    }
    pub fn polling_rate(self) -> &'static str {
        self.pick("Response Speed", "Velocidade de Resposta", "Velocidad de respuesta", "Vitesse de réponse")
    }
    pub fn polling_rate_sub(self) -> &'static str {
        self.pick(
            "Higher is smoother; lower saves battery",
            "Mais alto é mais suave; menor economiza bateria",
            "Más alto es más fluido; menor ahorra batería",
            "Plus haut est fluide ; plus bas économise",
        )
    }
    pub fn lod_title(self) -> &'static str {
        self.pick("Lift-Off Height", "Altura ao Levantar", "Altura al levantar", "Hauteur de soulèvement")
    }
    pub fn lod_sub(self) -> &'static str {
        self.pick(
            "Height before the cursor stops tracking",
            "Altura ao levantar antes de o cursor parar",
            "Altura al levantar antes de que pare el cursor",
            "Hauteur avant que le curseur ne s'arrête",
        )
    }
    pub fn lod_1mm(self) -> &'static str {
        self.pick("1 mm · Low", "1 mm · Baixa", "1 mm · Baja", "1 mm · Basse")
    }
    pub fn lod_2mm(self) -> &'static str {
        self.pick("2 mm · High", "2 mm · Alta", "2 mm · Alta", "2 mm · Haute")
    }
    pub fn debounce_title(self) -> &'static str {
        self.pick("Double-Click Protection", "Proteção contra Duplo Clique", "Protección de doble clic", "Protection double-clic")
    }
    pub fn debounce_sub(self) -> &'static str {
        self.pick(
            "Prevents accidental double clicks",
            "Evita cliques duplos acidentais",
            "Evita dobles clics accidentales",
            "Évite les doubles clics accidentels",
        )
    }
    pub fn motion_sync(self) -> &'static str {
        self.pick("Smooth Tracking", "Movimento Uniforme", "Movimiento uniforme", "Suivi fluide")
    }
    pub fn motion_sync_sub(self) -> &'static str {
        self.pick(
            "Keeps fast cursor motion steady and smooth",
            "Deixa o movimento do cursor mais constante",
            "Hace el movimiento del cursor más constante",
            "Rend le suivi du curseur plus régulier",
        )
    }
    pub fn ripple_control(self) -> &'static str {
        self.pick("Jitter Smoothing", "Suavização de Tremor", "Suavizado de vibración", "Lissage des tremblements")
    }
    pub fn ripple_control_sub(self) -> &'static str {
        self.pick(
            "Reduces tiny cursor shakes at high speed",
            "Reduz tremulações em velocidades muito altas",
            "Reduce vibraciones en velocidades muy altas",
            "Réduit les tremblements à très haute vitesse",
        )
    }
    pub fn angle_snapping(self) -> &'static str {
        self.pick("Straight-Line Assist", "Assistente de Linha Reta", "Asistente de línea recta", "Aide aux lignes droites")
    }
    pub fn angle_snapping_sub(self) -> &'static str {
        self.pick(
            "Helps keep horizontal and vertical lines straight",
            "Ajuda a manter movimentos em linha reta",
            "Ayuda a mantener trazos en línea recta",
            "Aide à garder les tracés en ligne droite",
        )
    }
    pub fn dpi_stages_group(self) -> &'static str {
        self.pick("Cursor Speed (DPI)", "Velocidade do Cursor (DPI)", "Velocidad del cursor (DPI)", "Vitesse du curseur (DPI)")
    }
    pub fn dpi_stages_desc(self) -> &'static str {
        self.pick(
            "Save up to 8 speeds to switch on the mouse",
            "Salve até 8 velocidades para alternar no mouse",
            "Guarda hasta 8 velocidades para alternar",
            "Enregistrez jusqu'à 8 vitesses de curseur",
        )
    }
    pub fn active_dpi_stage(self) -> &'static str {
        self.pick("Active Speed", "Velocidade Ativa", "Velocidad activa", "Vitesse active")
    }
    pub fn active_dpi_stage_sub(self) -> &'static str {
        self.pick(
            "Speed applied when you save changes",
            "Velocidade usada ao aplicar as alterações",
            "Velocidad aplicada al guardar los cambios",
            "Vitesse appliquée lors de l'enregistrement",
        )
    }
    pub fn stage_word(self) -> &'static str {
        self.pick("Level", "Nível", "Nivel", "Niveau")
    }
    pub fn enable_stage_tooltip(self) -> &'static str {
        self.pick(
            "Include in speed cycle",
            "Incluir ao alternar níveis",
            "Incluir al alternar niveles",
            "Inclure dans le cycle",
        )
    }

    pub fn button_mapping_group(self) -> &'static str {
        self.pick("Button Mapping", "Mapeamento de Botões", "Asignación de botones", "Attribution des boutons")
    }
    pub fn button_mapping_desc(self) -> &'static str {
        self.pick(
            "Choose what each button and wheel action does",
            "Escolha a ação de cada botão e da rodinha",
            "Elige qué hace cada botón y la rueda",
            "Choisissez l'action de chaque bouton et molette",
        )
    }
    pub fn physical_button_label(self, btn: PhysicalButton) -> &'static str {
        match btn {
            PhysicalButton::LeftClick => self.pick("Left Click", "Clique Esquerdo", "Clic izquierdo", "Clic gauche"),
            PhysicalButton::RightClick => self.pick("Right Click", "Clique Direito", "Clic derecho", "Clic droit"),
            PhysicalButton::MiddleClick => self.pick("Middle Click", "Botão do Meio", "Clic central", "Clic central"),
            PhysicalButton::SideForward => self.pick("Side Forward", "Lateral Avançar", "Lateral Adelante", "Latéral Avancer"),
            PhysicalButton::SideBackward => self.pick("Side Backward", "Lateral Voltar", "Lateral Atrás", "Latéral Précédent"),
            PhysicalButton::DpiButton => self.pick("Speed Button (DPI)", "Botão de DPI", "Botón de DPI", "Bouton DPI"),
            PhysicalButton::ScrollUp => self.pick("Scroll Up", "Rolar para Cima", "Desplazar arriba", "Défilement haut"),
            PhysicalButton::ScrollDown => self.pick("Scroll Down", "Rolar para Baixo", "Desplazar abajo", "Défilement bas"),
        }
    }
    pub fn physical_button_hint(self, btn: PhysicalButton) -> &'static str {
        match btn {
            PhysicalButton::LeftClick => self.pick(
                "Primary left button",
                "Botão principal esquerdo",
                "Botón principal izquierdo",
                "Bouton principal gauche",
            ),
            PhysicalButton::RightClick => self.pick(
                "Primary right button",
                "Botão principal direito",
                "Botón principal derecho",
                "Bouton principal droit",
            ),
            PhysicalButton::MiddleClick => self.pick(
                "Pressing the scroll wheel",
                "Clique na rodinha de rolagem",
                "Al presionar la rueda",
                "En appuyant sur la molette",
            ),
            PhysicalButton::SideForward => self.pick(
                "Front side button",
                "Botão lateral da frente",
                "Botón lateral delantero",
                "Bouton latéral avant",
            ),
            PhysicalButton::SideBackward => self.pick(
                "Rear side button",
                "Botão lateral de trás",
                "Botón lateral trasero",
                "Bouton latéral arrière",
            ),
            PhysicalButton::DpiButton => self.pick(
                "Button underneath the mouse",
                "Botão embaixo do mouse",
                "Botón debajo del ratón",
                "Bouton sous la souris",
            ),
            PhysicalButton::ScrollUp => self.pick(
                "Rolling the wheel up",
                "Girar a rodinha para cima",
                "Girar la rueda hacia arriba",
                "Tourner la molette vers le haut",
            ),
            PhysicalButton::ScrollDown => self.pick(
                "Rolling the wheel down",
                "Girar a rodinha para baixo",
                "Girar la rueda hacia abajo",
                "Tourner la molette vers le bas",
            ),
        }
    }
    pub fn button_action_label(self, action: &ButtonAction) -> String {
        match action {
            ButtonAction::LeftClick => self.pick("Left Click", "Clique Esquerdo", "Clic izquierdo", "Clic gauche").into(),
            ButtonAction::RightClick => self.pick("Right Click", "Clique Direito", "Clic derecho", "Clic droit").into(),
            ButtonAction::MiddleClick => self.pick("Middle Click", "Clique do Meio", "Clic central", "Clic central").into(),
            ButtonAction::Forward => self.pick("Forward", "Avançar", "Adelante", "Suivant").into(),
            ButtonAction::Backward => self.pick("Back", "Voltar", "Atrás", "Précédent").into(),
            ButtonAction::DoubleClick => self.pick("Double Click", "Duplo Clique", "Doble clic", "Double-clic").into(),
            ButtonAction::FireButton => self.pick("Triple Click", "Clique Triplo", "Triple clic", "Triple clic").into(),
            ButtonAction::DpiCycle => self.pick("Switch Speed (DPI)", "Alternar DPI", "Cambiar DPI", "Changer de DPI").into(),
            ButtonAction::DpiUp => self.pick("Increase Speed (DPI +)", "Aumentar DPI (+)", "Subir DPI (+)", "Augmenter DPI (+)").into(),
            ButtonAction::DpiDown => self.pick("Decrease Speed (DPI -)", "Diminuir DPI (-)", "Bajar DPI (-)", "Réduire DPI (-)").into(),
            ButtonAction::EasyAim => self.pick("Precision Aim", "Mira de Precisão", "Mira de precisión", "Visée de précision").into(),
            ButtonAction::ScrollUp => self.pick("Scroll Up", "Rolar para Cima", "Desplazar arriba", "Défiler vers le haut").into(),
            ButtonAction::ScrollDown => self.pick("Scroll Down", "Rolar para Baixo", "Desplazar abajo", "Défiler vers le bas").into(),
            ButtonAction::TiltLeft => self.pick("Scroll Left", "Rolar para Esquerda", "Desplazar izquierda", "Défiler à gauche").into(),
            ButtonAction::TiltRight => self.pick("Scroll Right", "Rolar para Direita", "Desplazar derecha", "Défiler à droite").into(),
            ButtonAction::PlayPause => self.pick("Play / Pause", "Reproduzir / Pausar", "Reproducir / Pausar", "Lecture / Pause").into(),
            ButtonAction::NextTrack => self.pick("Next Track", "Próxima Faixa", "Siguiente pista", "Piste suivante").into(),
            ButtonAction::PrevTrack => self.pick("Previous Track", "Faixa Anterior", "Pista anterior", "Piste précédente").into(),
            ButtonAction::VolumeUp => self.pick("Volume Up", "Aumentar Volume", "Subir volumen", "Augmenter le volume").into(),
            ButtonAction::VolumeDown => self.pick("Volume Down", "Diminuir Volume", "Bajar volumen", "Baisser le volume").into(),
            ButtonAction::Mute => self.pick("Mute", "Silenciar", "Silenciar", "Muet").into(),
            ButtonAction::BrowserBackward => self.pick("Browser Back", "Voltar Página", "Página anterior", "Page précédente").into(),
            ButtonAction::BrowserForward => self.pick("Browser Forward", "Avançar Página", "Página siguiente", "Page suivante").into(),
            ButtonAction::BrowserRefresh => self.pick("Refresh Page", "Atualizar Página", "Actualizar página", "Actualiser la page").into(),
            ButtonAction::Shortcut { modifiers: 0x01, hid_key: 0x06 } => self.pick("Copy (Ctrl+C)", "Copiar (Ctrl+C)", "Copiar (Ctrl+C)", "Copier (Ctrl+C)").into(),
            ButtonAction::Shortcut { modifiers: 0x01, hid_key: 0x19 } => self.pick("Paste (Ctrl+V)", "Colar (Ctrl+V)", "Pegar (Ctrl+V)", "Coller (Ctrl+V)").into(),
            ButtonAction::Shortcut { modifiers: 0x01, hid_key: 0x1D } => self.pick("Undo (Ctrl+Z)", "Desfazer (Ctrl+Z)", "Deshacer (Ctrl+Z)", "Annuler (Ctrl+Z)").into(),
            ButtonAction::Disabled => self.pick("Disabled", "Desativado", "Desactivado", "Désactivé").into(),
            ButtonAction::Macro { macro_name } => format!("Macro: {macro_name}"),
            other => other.display_label(),
        }
    }

    pub fn macro_library_group(self) -> &'static str {
        self.pick("Macro Library", "Suas Macros", "Tus macros", "Vos macros")
    }
    pub fn macro_library_desc(self) -> &'static str {
        self.pick(
            "Create key sequences and click any macro to edit",
            "Crie sequências de teclas e clique para editar",
            "Crea secuencias de teclas y haz clic para editar",
            "Créez des séquences et cliquez pour les modifier",
        )
    }
    pub fn new_macro_name(self) -> &'static str {
        self.pick("New Macro Name", "Nome da Nova Macro", "Nombre de la nueva macro", "Nom de la nouvelle macro")
    }
    pub fn add_macro(self) -> &'static str {
        self.pick("Create Macro", "Criar Macro", "Crear macro", "Créer macro")
    }
    pub fn no_macros_saved(self) -> &'static str {
        self.pick("No macros yet", "Nenhuma macro criada", "Aún no hay macros", "Aucune macro pour l'instant")
    }
    pub fn no_macros_sub(self) -> &'static str {
        self.pick(
            "Enter a name above and click Create Macro",
            "Digite um nome acima e clique em Criar Macro",
            "Escribe un nombre arriba y pulsa Crear macro",
            "Entrez un nom et cliquez sur Créer macro",
        )
    }
    pub fn delete_macro_tooltip(self) -> &'static str {
        self.pick("Delete macro", "Excluir macro", "Eliminar macro", "Supprimer la macro")
    }
    pub fn duplicate_action(self) -> &'static str {
        self.pick("Duplicate", "Duplicar", "Duplicar", "Dupliquer")
    }
    pub fn copy_word(self) -> &'static str {
        self.pick("Copy", "Cópia", "Copia", "Copie")
    }
    pub fn delete_action(self) -> &'static str {
        self.pick("Delete", "Excluir", "Eliminar", "Supprimer")
    }
    pub fn toggle_macro_tooltip(self) -> &'static str {
        self.pick(
            "Turn this macro on or off",
            "Ligar ou desligar esta macro",
            "Activar o desactivar esta macro",
            "Activer ou désactiver cette macro",
        )
    }
    pub fn macro_click_to_edit(self) -> &'static str {
        self.pick(
            "Click to edit steps",
            "Clique para editar os passos",
            "Haz clic para editar los pasos",
            "Cliquez pour modifier les étapes",
        )
    }
    pub fn macro_row_summary(self, trigger: &str, blocks: usize, events: usize) -> String {
        match self {
            Self::En => format!("{trigger} · {blocks} blocks · {events} of 46 actions"),
            Self::Pt => format!("{trigger} · {blocks} blocos · {events} de 46 ações"),
            Self::Es => format!("{trigger} · {blocks} bloques · {events} de 46 acciones"),
            Self::Fr => format!("{trigger} · {blocks} blocs · {events} sur 46 actions"),
        }
    }
    pub fn macro_dialog_subtitle(self, events: usize) -> String {
        match self {
            Self::En => format!("Sequence · {events} of 46 actions"),
            Self::Pt => format!("Sequência · {events} de 46 ações"),
            Self::Es => format!("Secuencia · {events} de 46 acciones"),
            Self::Fr => format!("Séquence · {events} sur 46 actions"),
        }
    }
    pub fn timeline_add_btn(self) -> &'static str {
        self.pick("Add", "Adicionar", "Añadir", "Ajouter")
    }
    pub fn block_delay(self) -> &'static str {
        self.pick("Pause", "Atraso", "Pausa", "Pause")
    }
    pub fn block_trigger_key(self) -> &'static str {
        self.pick("Trigger Button", "Tecla ativadora", "Botón activador", "Bouton déclencheur")
    }
    pub fn block_key_to_fire(self) -> &'static str {
        self.pick("Key to Press", "Tecla a ser disparada", "Tecla a pulsar", "Touche à déclencher")
    }
    pub fn block_loop_start(self) -> &'static str {
        self.pick("Start Loop", "Início de loop", "Inicio de bucle", "Début de boucle")
    }
    pub fn block_loop_end(self) -> &'static str {
        self.pick("End Loop", "Final de loop", "Final de bucle", "Fin de boucle")
    }
    pub fn trigger_mandatory_sub(self) -> &'static str {
        self.pick(
            "Mouse button that starts this sequence",
            "Botão do mouse que inicia esta sequência",
            "Botón del ratón que inicia esta secuencia",
            "Bouton qui déclenche cette séquence",
        )
    }
    pub fn trigger_pinned_badge(self) -> &'static str {
        self.pick("Always first", "Fixa no topo", "Fija arriba", "Toujours en haut")
    }
    pub fn trigger_locked_tooltip(self) -> &'static str {
        self.pick(
            "Always stays at the top of the sequence",
            "Permanece sempre no topo da sequência",
            "Permanece siempre al inicio de la secuencia",
            "Reste toujours en haut de la séquence",
        )
    }
    pub fn key_fire_action_label(self, action: KeyFireAction) -> &'static str {
        match action {
            KeyFireAction::Tap => self.pick("Tap", "Tocar", "Pulsar", "Appuyer"),
            KeyFireAction::Down => self.pick("Hold", "Pressionar", "Mantener", "Maintenir"),
            KeyFireAction::Up => self.pick("Release", "Soltar", "Soltar", "Relâcher"),
        }
    }
    pub fn repeat_fixed(self) -> &'static str {
        self.pick("Repeat times", "Repetir vezes", "Repetir veces", "Répéter (fois)")
    }
    pub fn repeat_while_held(self) -> &'static str {
        self.pick("While Held", "Enquanto segurar", "Al mantener", "Tant que maintenu")
    }
    pub fn repeat_toggle(self) -> &'static str {
        self.pick("Toggle On/Off", "Alternar", "Alternar", "Basculer")
    }
    pub fn drag_handle_tooltip(self) -> &'static str {
        self.pick(
            "Drag to reorder",
            "Arraste para reordenar",
            "Arrastra para reordenar",
            "Glissez pour réorganiser",
        )
    }
    pub fn remove_block_tooltip(self) -> &'static str {
        self.pick("Remove block", "Remover bloco", "Eliminar bloque", "Supprimer le bloc")
    }
    pub fn timeline_empty_title(self) -> &'static str {
        self.pick("No steps yet", "Nenhum passo adicionado", "Aún no hay pasos", "Aucune étape pour l'instant")
    }
    pub fn timeline_empty_sub(self) -> &'static str {
        self.pick(
            "Click Add below to insert keys, pauses, or loops",
            "Clique em Adicionar para inserir teclas ou pausas",
            "Haz clic en Añadir para insertar teclas o pausas",
            "Cliquez sur Ajouter pour insérer touches ou pauses",
        )
    }
    pub fn warn_unmatched_loop(self) -> &'static str {
        self.pick(
            "Every Start Loop needs a matching End Loop",
            "Todo Início de loop precisa de um Final de loop",
            "Cada Inicio de bucle necesita un Final de bucle",
            "Chaque Début de boucle exige une Fin de boucle",
        )
    }
    pub fn warn_exceeds_limit(self) -> &'static str {
        self.pick(
            "Limit of 46 actions exceeded; extras won't run",
            "Limite de 46 ações excedido; extras serão ignoradas",
            "Límite de 46 acciones superado; el resto se omite",
            "Limite de 46 actions dépassée ; surplus ignoré",
        )
    }
    pub fn clear_blocks_btn(self) -> &'static str {
        self.pick("Clear All", "Limpar Blocos", "Limpiar bloques", "Tout effacer")
    }
    pub fn close_btn(self) -> &'static str {
        self.pick("Done", "Concluir", "Listo", "Terminer")
    }
    pub fn loop_end_sub(self) -> &'static str {
        self.pick(
            "Ends the repetition started above",
            "Encerra a repetição iniciada acima",
            "Termina la repetición iniciada arriba",
            "Termine la répétition commencée plus haut",
        )
    }

    pub fn device_status_group(self) -> &'static str {
        self.pick("Mouse Status", "Status do Mouse", "Estado del ratón", "État de la souris")
    }
    pub fn device_status_desc(self) -> &'static str {
        self.pick(
            "Check connection type and remaining battery",
            "Veja a conexão atual e a bateria restante",
            "Consulta la conexión y la batería restante",
            "Vérifiez la connexion et la batterie restante",
        )
    }
    pub fn connection_title(self) -> &'static str {
        self.pick("Connection", "Conexão", "Conexión", "Connexion")
    }
    pub fn battery_level_title(self) -> &'static str {
        self.pick("Battery Level", "Nível de Bateria", "Nivel de batería", "Niveau de batterie")
    }
    pub fn disconnected_detail(self) -> &'static str {
        self.pick(
            "Connect the cable or wireless receiver",
            "Conecte o cabo ou o receptor sem fio",
            "Conecta el cable o el receptor inalámbrico",
            "Branchez le câble ou le récepteur sans fil",
        )
    }
    pub fn unavailable(self) -> &'static str {
        self.pick("Unavailable", "Indisponível", "No disponible", "Indisponible")
    }
    pub fn charging_usb(self) -> &'static str {
        self.pick("Charging via cable", "Carregando pelo cabo", "Cargando por cable", "En charge par câble")
    }
    pub fn waiting_heartbeat(self) -> &'static str {
        self.pick(
            "Move the mouse to read the battery...",
            "Mova o mouse para ler a bateria...",
            "Mueve el ratón para leer la batería...",
            "Bougez la souris pour lire la batterie...",
        )
    }
    pub fn power_mgmt_group(self) -> &'static str {
        self.pick("Battery Saving", "Economia de Energia", "Ahorro de energía", "Économie d'énergie")
    }
    pub fn power_mgmt_desc(self) -> &'static str {
        self.pick(
            "Set idle time before the mouse saves power",
            "Defina o tempo sem uso para economizar bateria",
            "Define el tiempo sin uso para ahorrar batería",
            "Définissez le délai avant économie d'énergie",
        )
    }
    pub fn sleep_timer_title(self) -> &'static str {
        self.pick("Light Sleep (minutes)", "Repouso Leve (minutos)", "Reposo ligero (minutos)", "Veille légère (minutes)")
    }
    pub fn sleep_timer_sub(self) -> &'static str {
        self.pick(
            "Rests when idle and wakes as soon as you move",
            "Descansa parado e acorda assim que você mexer",
            "Descansa sin uso y despierta al moverlo",
            "Se repose à l'arrêt et s'éveille au mouvement",
        )
    }
    pub fn deep_sleep_title(self) -> &'static str {
        self.pick("Deep Sleep (minutes)", "Repouso Profundo (minutos)", "Reposo profundo (minutos)", "Veille profonde (minutes)")
    }
    pub fn deep_sleep_sub(self) -> &'static str {
        self.pick(
            "Maximum saving; click any button to wake",
            "Economia máxima; clique para acordar",
            "Ahorro máximo; haz clic para despertar",
            "Économie maximale ; cliquez pour réveiller",
        )
    }

    pub fn app_settings_group(self) -> &'static str {
        self.pick("Application", "Aplicativo", "Aplicación", "Application")
    }
    pub fn app_settings_desc(self) -> &'static str {
        self.pick(
            "Customize startup, tray behavior, and appearance",
            "Personalize inicialização, bandeja e aparência",
            "Personaliza inicio, bandeja y apariencia",
            "Personnalisez démarrage, barre et apparence",
        )
    }
    pub fn autostart_title(self) -> &'static str {
        self.pick("Start with System", "Iniciar com o Sistema", "Iniciar con el sistema", "Démarrer avec le système")
    }
    pub fn autostart_sub(self) -> &'static str {
        self.pick(
            "Opens quietly in the tray when you sign in",
            "Abre na bandeja ao ligar o computador",
            "Se abre en la bandeja al encender el equipo",
            "S'ouvre dans la barre au démarrage",
        )
    }
    pub fn persist_tray_title(self) -> &'static str {
        self.pick("Keep in System Tray", "Manter na Bandeja", "Mantener en la bandeja", "Garder dans la barre système")
    }
    pub fn persist_tray_sub(self) -> &'static str {
        self.pick(
            "Keeps a battery icon in the tray when closed",
            "Mantém o ícone de bateria na bandeja ao fechar",
            "Mantiene el icono de batería al cerrar",
            "Garde l'icône de batterie à la fermeture",
        )
    }
    pub fn theme_title(self) -> &'static str {
        self.pick("Appearance", "Aparência", "Apariencia", "Apparence")
    }
    pub fn theme_sub(self) -> &'static str {
        self.pick(
            "Light, dark, or match your desktop",
            "Claro, escuro ou seguir o computador",
            "Claro, oscuro o igual que tu equipo",
            "Clair, sombre ou identique au bureau",
        )
    }
    pub fn theme_system(self) -> &'static str {
        self.pick("Follow System", "Seguir Sistema", "Seguir sistema", "Suivre le système")
    }
    pub fn theme_light(self) -> &'static str {
        self.pick("Light", "Claro", "Claro", "Clair")
    }
    pub fn theme_dark(self) -> &'static str {
        self.pick("Dark", "Escuro", "Oscuro", "Sombre")
    }
    pub fn language_title(self) -> &'static str {
        self.pick("Language", "Idioma", "Idioma", "Langue")
    }
    pub fn language_sub(self) -> &'static str {
        self.pick(
            "Language used across the app",
            "Idioma dos menus e textos",
            "Idioma de los menús y textos",
            "Langue des menus et des textes",
        )
    }
    pub fn backup_group(self) -> &'static str {
        self.pick("Backup & Restore", "Backup e Restauração", "Copia de seguridad", "Sauvegarde et restauration")
    }
    pub fn backup_desc(self) -> &'static str {
        self.pick(
            "Save or restore a copy of your settings",
            "Salve ou recupere uma cópia das suas opções",
            "Guarda o restaura una copia de tus ajustes",
            "Enregistrez ou restaurez vos réglages",
        )
    }
    pub fn export_config_title(self) -> &'static str {
        self.pick("Save Backup", "Salvar Backup", "Guardar respaldo", "Enregistrer une sauvegarde")
    }
    pub fn export_config_sub(self) -> &'static str {
        self.pick(
            "Save profiles, macros, and preferences",
            "Salva perfis, macros e preferências",
            "Guarda perfiles, macros y preferencias",
            "Enregistre profils, macros et préférences",
        )
    }
    pub fn export_btn(self) -> &'static str {
        self.pick("Export", "Exportar", "Exportar", "Exporter")
    }
    pub fn import_config_title(self) -> &'static str {
        self.pick("Restore Backup", "Restaurar Backup", "Restaurar respaldo", "Restaurer une sauvegarde")
    }
    pub fn import_config_sub(self) -> &'static str {
        self.pick(
            "Load profiles, macros, and preferences",
            "Carrega perfis, macros e preferências",
            "Carga perfiles, macros y preferencias",
            "Charge profils, macros et préférences",
        )
    }
    pub fn import_btn(self) -> &'static str {
        self.pick("Import", "Importar", "Importar", "Importer")
    }
    pub fn dialog_export_title(self) -> &'static str {
        self.pick("Save Backup", "Salvar Backup", "Guardar copia de seguridad", "Enregistrer la sauvegarde")
    }
    pub fn dialog_import_title(self) -> &'static str {
        self.pick("Restore Backup", "Restaurar Backup", "Restaurar copia de seguridad", "Restaurer la sauvegarde")
    }
    pub fn json_filter_name(self) -> &'static str {
        self.pick("Backup files (*.json)", "Arquivos de backup (*.json)", "Archivos de respaldo (*.json)", "Fichiers de sauvegarde (*.json)")
    }
    pub fn toast_exported(self) -> &'static str {
        self.pick(
            "Backup saved",
            "Backup salvo",
            "Respaldo guardado",
            "Sauvegarde enregistrée",
        )
    }
    pub fn toast_imported(self) -> &'static str {
        self.pick(
            "Backup restored — click Apply to save",
            "Backup restaurado — clique em Aplicar",
            "Respaldo restaurado — pulsa Aplicar",
            "Sauvegarde restaurée — cliquez sur Appliquer",
        )
    }
    pub fn toast_export_failed(self) -> &'static str {
        self.pick("Could not save backup:", "Não foi possível salvar:", "No se pudo guardar:", "Échec de sauvegarde :")
    }
    pub fn toast_import_failed(self) -> &'static str {
        self.pick("Could not read backup:", "Não foi possível ler:", "No se pudo leer:", "Impossible de lire :")
    }
    pub fn about_group(self) -> &'static str {
        self.pick("About", "Sobre", "Acerca de", "À propos")
    }
    pub fn version_label(self, v: &str) -> String {
        match self {
            Self::En => format!("Version {v}"),
            Self::Pt => format!("Versão {v}"),
            Self::Es => format!("Versión {v}"),
            Self::Fr => format!("Version {v}"),
        }
    }
    pub fn author_title(self) -> &'static str {
        self.pick("Author", "Autor", "Autor", "Auteur")
    }
    pub fn repository_title(self) -> &'static str {
        self.pick("Project Page", "Página do Projeto", "Página del proyecto", "Page du projet")
    }
    pub fn open_github(self) -> &'static str {
        self.pick("Open on GitHub", "Abrir no GitHub", "Abrir en GitHub", "Ouvrir sur GitHub")
    }
    pub fn license_title(self) -> &'static str {
        self.pick("License", "Licença", "Licencia", "Licence")
    }
    pub fn disclaimer_text(self) -> &'static str {
        self.pick(
            "Note: Independent, community-made open-source app, \
             not affiliated with or endorsed by Attack Shark or its parent company.",
            "Aviso: Aplicativo open-source independente feito pela comunidade, \
             sem vínculo ou afiliação com a Attack Shark ou a empresa dona da marca.",
            "Aviso: Aplicación de código abierto independiente hecha por la comunidad, \
             sin relación ni afiliación con Attack Shark ni su empresa matriz.",
            "Remarque : Application open-source indépendante créée par la communauté, \
             sans lien ni affiliation avec Attack Shark ou sa société mère.",
        )
    }
}
