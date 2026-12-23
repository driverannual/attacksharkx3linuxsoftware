use std::env;

use x3_core::{
    AppLanguage, ButtonAction, ConnectionMode, KeyFireAction, PhysicalButton, PollingRate,
};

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
        self.pick("Macros", "Macros", "Macros", "Macros")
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
            "Vous avez des modifications non enregistrées. Appliquer ?",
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
            "Save your changes to the mouse",
            "Salvar suas alterações no mouse",
            "Guardar tus cambios en el ratón",
            "Enregistrer vos modifications sur la souris",
        )
    }
    pub fn reset_tooltip(self) -> &'static str {
        self.pick(
            "Restore default mouse settings",
            "Restaurar as configurações padrão do mouse",
            "Restaurar los ajustes predeterminados del ratón",
            "Rétablir les paramètres par défaut de la souris",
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
            "Mouse not found — plug in the cable or wireless receiver",
            "Mouse não encontrado — conecte o cabo ou o receptor sem fio",
            "Ratón no encontrado — conecta el cable o el receptor inalámbrico",
            "Souris introuvable — branchez le câble ou le récepteur sans fil",
        )
    }
    pub fn banner_sleeping(self) -> &'static str {
        self.pick(
            "Your mouse is resting — move or click it before saving changes",
            "Seu mouse está em repouso — mova ou clique nele antes de salvar",
            "Tu ratón está en reposo — muévelo o haz clic antes de guardar",
            "Votre souris est en veille — bougez-la ou cliquez avant d'enregistrer",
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
    pub fn toast_no_changes(self) -> &'static str {
        self.pick(
            "Everything is already up to date",
            "Tudo já está atualizado",
            "Todo ya está actualizado",
            "Tout est déjà à jour",
        )
    }
    pub fn toast_applied_prefix(self) -> &'static str {
        self.pick(
            "Settings saved on mouse ·",
            "Alterações salvas no mouse ·",
            "Cambios guardados en el ratón ·",
            "Modifications enregistrées ·",
        )
    }
    pub fn toast_connected_via(self) -> &'static str {
        self.pick("Mouse connected ·", "Mouse conectado ·", "Ratón conectado ·", "Souris connectée ·")
    }
    pub fn toast_no_device_saved_local(self) -> &'static str {
        self.pick(
            "Mouse not connected — changes were saved on this computer",
            "Mouse desconectado — alterações salvas neste computador",
            "Ratón desconectado — cambios guardados en este equipo",
            "Souris non connectée — modifications enregistrées sur cet ordinateur",
        )
    }
    pub fn toast_reset(self) -> &'static str {
        self.pick(
            "Default settings restored — click Apply to save on the mouse",
            "Padrões restaurados — clique em Aplicar para salvar no mouse",
            "Valores restaurados — haz clic en Aplicar para guardar en el ratón",
            "Paramètres rétablis — cliquez sur Appliquer pour enregistrer",
        )
    }

    pub fn perf_sensor_group(self) -> &'static str {
        self.pick("Movement & Clicks", "Movimento e Cliques", "Movimiento y clics", "Mouvement et clics")
    }
    pub fn perf_sensor_desc(self) -> &'static str {
        self.pick(
            "Adjust how smooth, accurate, and responsive your mouse feels",
            "Ajuste a precisão, fluidez e velocidade de resposta do mouse",
            "Ajusta la precisión, fluidez y rapidez de respuesta del ratón",
            "Ajustez la précision, la fluidité et la réactivité de votre souris",
        )
    }
    pub fn polling_rate(self) -> &'static str {
        self.pick("Response Speed", "Velocidade de Resposta", "Velocidad de respuesta", "Vitesse de réponse")
    }
    pub fn polling_rate_sub(self) -> &'static str {
        self.pick(
            "Higher speeds make movement feel smoother, while lower speeds save more battery",
            "Valores maiores deixam o cursor mais suave e ágil; valores menores economizam bateria",
            "Valores más altos hacen el movimiento más fluido; valores más bajos ahorran batería",
            "Des valeurs élevées rendent le curseur plus fluide ; plus basses, elles économisent la batterie",
        )
    }
    pub fn polling_label(self, rate: PollingRate) -> &'static str {
        match rate {
            PollingRate::Hz125 => self.pick(
                "125 Hz · Battery Saver",
                "125 Hz · Economia de Bateria",
                "125 Hz · Ahorro de batería",
                "125 Hz · Économie d'énergie",
            ),
            PollingRate::Hz250 => self.pick(
                "250 Hz · Everyday Use",
                "250 Hz · Uso Diário",
                "250 Hz · Uso diario",
                "250 Hz · Quotidien",
            ),
            PollingRate::Hz500 => self.pick("500 Hz · Gaming", "500 Hz · Jogos", "500 Hz · Juegos", "500 Hz · Jeu"),
            PollingRate::Hz1000 => self.pick("1000 Hz · Competitive", "1000 Hz · Competitivo", "1000 Hz · Competitivo", "1000 Hz · Compétitif"),
        }
    }
    pub fn lod_title(self) -> &'static str {
        self.pick("Lift-Off Height", "Altura ao Levantar", "Altura al levantar", "Hauteur de soulèvement")
    }
    pub fn lod_sub(self) -> &'static str {
        self.pick(
            "Choose how high you can lift the mouse before the cursor stops moving",
            "Define o quanto você pode levantar o mouse antes do cursor parar de se mover",
            "Define qué tanto puedes levantar el ratón antes de que el cursor se detenga",
            "Choisissez à quelle hauteur le curseur s'arrête lorsque vous soulevez la souris",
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
            "Prevents accidental double clicks; smaller numbers make clicks feel more instant",
            "Evita cliques duplos sem querer; valores menores deixam a resposta do clique mais rápida",
            "Evita dobles clics accidentales; valores menores hacen el clic más inmediato",
            "Évite les doubles clics involontaires ; des valeurs basses rendent le clic plus instantané",
        )
    }
    pub fn motion_sync(self) -> &'static str {
        self.pick("Smooth Tracking", "Movimento Uniforme", "Movimiento uniforme", "Suivi fluide")
    }
    pub fn motion_sync_sub(self) -> &'static str {
        self.pick(
            "Keeps cursor motion steadier and more consistent during fast movements",
            "Deixa o movimento do cursor mais constante e previsível durante movimentos rápidos",
            "Mantiene el movimiento del cursor más constante y predecible en giros rápidos",
            "Rend le déplacement du curseur plus régulier et constant lors des mouvements rapides",
        )
    }
    pub fn ripple_control(self) -> &'static str {
        self.pick("Jitter Smoothing", "Suavização de Tremor", "Suavizado de vibración", "Lissage des tremblements")
    }
    pub fn ripple_control_sub(self) -> &'static str {
        self.pick(
            "Softens tiny unintended cursor shakes when using very high sensitivity",
            "Reduz pequenas tremulações no cursor ao usar sensibilidades muito altas",
            "Reduce pequeñas vibraciones del cursor cuando usas sensibilidades muy altas",
            "Atténue les légers tremblements du curseur à très haute sensibilité",
        )
    }
    pub fn angle_snapping(self) -> &'static str {
        self.pick("Straight-Line Assist", "Assistente de Linha Reta", "Asistente de línea recta", "Aide aux lignes droites")
    }
    pub fn angle_snapping_sub(self) -> &'static str {
        self.pick(
            "Helps keep your cursor steady along straight horizontal or vertical paths",
            "Ajuda a manter o cursor firme em movimentos quase retos na horizontal ou vertical",
            "Ayuda a mantener el cursor firme en trazos horizontales o verticales",
            "Aide à garder le curseur droit sur les déplacements horizontaux ou verticaux",
        )
    }
    pub fn dpi_stages_group(self) -> &'static str {
        self.pick("Cursor Speed (DPI)", "Velocidade do Cursor (DPI)", "Velocidad del cursor (DPI)", "Vitesse du curseur (DPI)")
    }
    pub fn dpi_stages_desc(self) -> &'static str {
        self.pick(
            "Save up to 8 cursor speeds and switch between them anytime with the mouse button",
            "Salve até 8 velocidades diferentes para alternar rapidamente usando o botão do mouse",
            "Guarda hasta 8 velocidades y cámbialas cuando quieras con el botón del ratón",
            "Enregistrez jusqu'à 8 vitesses et passez de l'une à l'autre avec le bouton de la souris",
        )
    }
    pub fn active_dpi_stage(self) -> &'static str {
        self.pick("Active Speed", "Velocidade Ativa", "Velocidad activa", "Vitesse active")
    }
    pub fn active_dpi_stage_sub(self) -> &'static str {
        self.pick(
            "Speed that will be selected as soon as you save your changes",
            "Velocidade que será ativada assim que você aplicar as alterações",
            "Velocidad que quedará activa en cuanto apliques los cambios",
            "Vitesse qui sera activée dès que vous appliquerez les modifications",
        )
    }
    pub fn stage_word(self) -> &'static str {
        self.pick("Level", "Nível", "Nivel", "Niveau")
    }
    pub fn enable_stage_tooltip(self) -> &'static str {
        self.pick(
            "Include this speed when switching levels",
            "Incluir esta velocidade ao alternar os níveis",
            "Incluir esta velocidad al alternar niveles",
            "Inclure cette vitesse lors du changement de niveau",
        )
    }

    pub fn button_mapping_group(self) -> &'static str {
        self.pick("Button Mapping", "Mapeamento de Botões", "Asignación de botones", "Attribution des boutons")
    }
    pub fn button_mapping_desc(self) -> &'static str {
        self.pick(
            "Choose what each button and scroll direction does when used",
            "Escolha o que cada botão e a rodinha do mouse fazem ao serem acionados",
            "Elige qué hace cada botón y la rueda del ratón al usarlos",
            "Choisissez l'action déclenchée par chaque bouton et par la molette",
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
                "Pressing down on the scroll wheel",
                "Ao pressionar a rodinha de rolagem",
                "Al presionar la rueda de desplazamiento",
                "En appuyant sur la molette",
            ),
            PhysicalButton::SideForward => self.pick(
                "Front thumb button on the left side",
                "Botão lateral da frente",
                "Botón lateral delantero",
                "Bouton latéral avant",
            ),
            PhysicalButton::SideBackward => self.pick(
                "Rear thumb button on the left side",
                "Botão lateral de trás",
                "Botón lateral trasero",
                "Bouton latéral arrière",
            ),
            PhysicalButton::DpiButton => self.pick(
                "Button underneath the mouse",
                "Botão localizado embaixo do mouse",
                "Botón en la parte inferior del ratón",
                "Bouton situé sous la souris",
            ),
            PhysicalButton::ScrollUp => self.pick(
                "Rolling the wheel upward",
                "Girar a rodinha para cima",
                "Girar la rueda hacia arriba",
                "Faire tourner la molette vers le haut",
            ),
            PhysicalButton::ScrollDown => self.pick(
                "Rolling the wheel downward",
                "Girar a rodinha para baixo",
                "Girar la rueda hacia abajo",
                "Faire tourner la molette vers le bas",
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
            "Create automatic key sequences, turn them on when needed, and click any macro to edit",
            "Crie sequências automáticas de teclas, ative quando quiser e clique em uma macro para editar",
            "Crea secuencias automáticas de teclas, actívalas cuando quieras y haz clic para editar",
            "Créez des séquences automatiques de touches, activez-les et cliquez pour modifier",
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
            "Give your macro a name above and click Create Macro to get started",
            "Escolha um nome acima e clique em Criar Macro para começar",
            "Escribe un nombre arriba y haz clic en Crear macro para empezar",
            "Saisissez un nom ci-dessus puis cliquez sur Créer macro pour commencer",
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
            Self::En => format!("Sequence · {events} of 46 actions used"),
            Self::Pt => format!("Sequência · {events} de 46 ações usadas"),
            Self::Es => format!("Secuencia · {events} de 46 acciones usadas"),
            Self::Fr => format!("Séquence · {events} sur 46 actions utilisées"),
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
            "The mouse button that starts this sequence — always stays at the top",
            "Botão do mouse que inicia esta sequência — sempre fica no topo",
            "Botón del ratón que inicia esta secuencia — siempre permanece arriba",
            "Le bouton de la souris qui lance cette séquence — reste toujours en haut",
        )
    }
    pub fn trigger_pinned_badge(self) -> &'static str {
        self.pick("Always first", "Fixa no topo", "Fija arriba", "Toujours en haut")
    }
    pub fn trigger_locked_tooltip(self) -> &'static str {
        self.pick(
            "The trigger button always stays at the top of the sequence",
            "O botão ativador sempre permanece no topo da sequência",
            "El botón activador siempre permanece al principio de la secuencia",
            "Le bouton déclencheur reste toujours en haut de la séquence",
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
            "Drag to change order",
            "Arraste para mudar a ordem",
            "Arrastra para cambiar el orden",
            "Glissez pour changer l'ordre",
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
            "Click Add below to build your sequence with keys, pauses, and loops",
            "Clique em Adicionar abaixo para montar sua sequência com teclas, atrasos e repetições",
            "Haz clic en Añadir abajo para armar tu secuencia con teclas, pausas y bucles",
            "Cliquez sur Ajouter ci-dessous pour composer votre séquence avec touches, pauses et boucles",
        )
    }
    pub fn warn_unmatched_loop(self) -> &'static str {
        self.pick(
            "Check your loops: every Start Loop needs a matching End Loop",
            "Confira suas repetições: todo Início de loop precisa de um Final de loop",
            "Revisa tus bucles: cada Inicio de bucle necesita un Final de bucle",
            "Vérifiez vos boucles : chaque Début de boucle doit avoir une Fin de boucle",
        )
    }
    pub fn warn_exceeds_limit(self) -> &'static str {
        self.pick(
            "The mouse supports up to 46 actions per macro — extra actions won't run",
            "O mouse suporta até 46 ações por macro — as ações extras não serão executadas",
            "El ratón admite hasta 46 acciones por macro — las adicionales no se ejecutarán",
            "La souris prend en charge jusqu'à 46 actions par macro — le surplus sera ignoré",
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
            "Marks where the repetition started above ends",
            "Marca onde termina a repetição iniciada acima",
            "Marca dónde termina la repetición iniciada arriba",
            "Indique où se termine la répétition commencée plus haut",
        )
    }

    pub fn device_status_group(self) -> &'static str {
        self.pick("Mouse Status", "Status do Mouse", "Estado del ratón", "État de la souris")
    }
    pub fn device_status_desc(self) -> &'static str {
        self.pick(
            "See how your mouse is connected and check its remaining battery",
            "Acompanhe como o mouse está conectado e quanto resta de bateria",
            "Consulta cómo está conectado tu ratón y cuánta batería le queda",
            "Consultez le mode de connexion et l'autonomie restante de votre souris",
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
            "Plug in your mouse using the cable or wireless receiver to get started",
            "Conecte o mouse pelo cabo ou pelo receptor sem fio para começar",
            "Conecta tu ratón con el cable o el receptor inalámbrico para empezar",
            "Branchez votre souris par câble ou récepteur sans fil pour commencer",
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
            "Move the mouse to check the battery level...",
            "Mova o mouse para atualizar o nível da bateria...",
            "Mueve el ratón para comprobar el nivel de batería...",
            "Bougez la souris pour vérifier le niveau de batterie...",
        )
    }
    pub fn power_mgmt_group(self) -> &'static str {
        self.pick("Battery Saving", "Economia de Energia", "Ahorro de energía", "Économie d'énergie")
    }
    pub fn power_mgmt_desc(self) -> &'static str {
        self.pick(
            "Choose how long the mouse waits while idle before saving power",
            "Escolha quanto tempo sem uso o mouse espera antes de economizar energia",
            "Elige cuánto tiempo sin uso espera el ratón antes de ahorrar energía",
            "Choisissez le délai d'inactivité avant que la souris économise sa batterie",
        )
    }
    pub fn sleep_timer_title(self) -> &'static str {
        self.pick("Light Sleep (minutes)", "Repouso Leve (minutos)", "Reposo ligero (minutos)", "Veille légère (minutes)")
    }
    pub fn sleep_timer_sub(self) -> &'static str {
        self.pick(
            "Rests after sitting idle and wakes up the instant you move it",
            "Descansa após esse tempo sem uso e acorda na hora assim que você mexer",
            "Descansa tras ese tiempo sin uso y despierta al instante al moverlo",
            "Se met au repos en cas d'inactivité et se réveille dès le moindre mouvement",
        )
    }
    pub fn deep_sleep_title(self) -> &'static str {
        self.pick("Deep Sleep (minutes)", "Repouso Profundo (minutos)", "Reposo profundo (minutos)", "Veille profonde (minutes)")
    }
    pub fn deep_sleep_sub(self) -> &'static str {
        self.pick(
            "Saves maximum battery after longer breaks; click any button to wake it up",
            "Economiza o máximo de bateria em pausas longas; clique em qualquer botão para acordar",
            "Ahorra el máximo de batería en pausas largas; haz clic en cualquier botón para despertar",
            "Économise un maximum de batterie lors des longues pauses ; cliquez pour réveiller",
        )
    }

    pub fn app_settings_group(self) -> &'static str {
        self.pick("Application", "Aplicativo", "Aplicación", "Application")
    }
    pub fn app_settings_desc(self) -> &'static str {
        self.pick(
            "Personalize how the app starts, behaves, and looks on your computer",
            "Personalize como o aplicativo abre, funciona e aparece no seu computador",
            "Personaliza cómo se abre, funciona y luce la aplicación en tu equipo",
            "Personnalisez le démarrage, le comportement et l'apparence de l'application",
        )
    }
    pub fn autostart_title(self) -> &'static str {
        self.pick("Start with System", "Iniciar com o Sistema", "Iniciar con el sistema", "Démarrer avec le système")
    }
    pub fn autostart_sub(self) -> &'static str {
        self.pick(
            "Opens quietly in the system tray as soon as you turn on your computer",
            "Abre discretamente na barra do sistema assim que você ligar o computador",
            "Se abre discretamente en la bandeja al encender tu equipo",
            "S'ouvre discrètement dans la barre système dès le démarrage de l'ordinateur",
        )
    }
    pub fn persist_tray_title(self) -> &'static str {
        self.pick("Keep in System Tray", "Manter na Bandeja", "Mantener en la bandeja", "Garder dans la barre système")
    }
    pub fn persist_tray_sub(self) -> &'static str {
        self.pick(
            "When you close the window, keeps an icon showing your mouse battery level",
            "Ao fechar a janela, mantém um ícone na barra mostrando o nível de bateria",
            "Al cerrar la ventana, mantiene un icono en la bandeja mostrando la batería",
            "À la fermeture de la fenêtre, garde une icône affichant le niveau de batterie",
        )
    }
    pub fn theme_title(self) -> &'static str {
        self.pick("Appearance", "Aparência", "Apariencia", "Apparence")
    }
    pub fn theme_sub(self) -> &'static str {
        self.pick(
            "Switch between light, dark, or match your computer automatically",
            "Escolha entre claro, escuro ou acompanhe o tema do seu computador",
            "Elige entre claro, oscuro o sigue automáticamente el tema de tu equipo",
            "Choisissez clair, sombre ou suivez automatiquement le thème de l'ordinateur",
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
            "Choose the language used across all menus and messages",
            "Escolha o idioma usado nos menus e mensagens do aplicativo",
            "Elige el idioma usado en los menús y mensajes de la aplicación",
            "Choisissez la langue utilisée dans les menus et les messages",
        )
    }
    pub fn backup_group(self) -> &'static str {
        self.pick("Backup & Restore", "Backup e Restauração", "Copia de seguridad", "Sauvegarde et restauration")
    }
    pub fn backup_desc(self) -> &'static str {
        self.pick(
            "Save a copy of your settings and macros, or restore a backup anytime",
            "Guarde uma cópia das suas configurações e macros ou recupere um backup quando precisar",
            "Guarda una copia de tus ajustes y macros, o restaura un respaldo cuando lo necesites",
            "Conservez une copie de vos réglages et macros, ou restaurez une sauvegarde à tout moment",
        )
    }
    pub fn export_config_title(self) -> &'static str {
        self.pick("Save Backup", "Salvar Backup", "Guardar respaldo", "Enregistrer une sauvegarde")
    }
    pub fn export_config_sub(self) -> &'static str {
        self.pick(
            "Creates a backup file with your profiles, macros, and preferences",
            "Cria um arquivo de backup com todos os seus perfis, macros e preferências",
            "Crea un archivo de respaldo con tus perfiles, macros y preferencias",
            "Crée un fichier de sauvegarde avec vos profils, macros et préférences",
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
            "Loads your profiles, macros, and preferences from a saved backup",
            "Recupera seus perfis, macros e preferências a partir de um backup salvo",
            "Recupera tus perfiles, macros y preferencias desde una copia guardada",
            "Récupère vos profils, macros et préférences depuis une sauvegarde",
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
            "Backup saved successfully",
            "Backup salvo com sucesso",
            "Copia de seguridad guardada",
            "Sauvegarde enregistrée avec succès",
        )
    }
    pub fn toast_imported(self) -> &'static str {
        self.pick(
            "Backup restored — click Apply to save on the mouse",
            "Backup restaurado — clique em Aplicar para salvar no mouse",
            "Respaldo restaurado — haz clic en Aplicar para guardar en el ratón",
            "Sauvegarde restaurée — cliquez sur Appliquer pour enregistrer",
        )
    }
    pub fn toast_export_failed(self) -> &'static str {
        self.pick("Could not save backup:", "Não foi possível salvar o backup:", "No se pudo guardar la copia:", "Impossible d'enregistrer la sauvegarde :")
    }
    pub fn toast_import_failed(self) -> &'static str {
        self.pick("Could not read backup file:", "Não foi possível ler o backup:", "No se pudo leer el respaldo:", "Impossible de lire la sauvegarde :")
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
            "Note: This is an independent, community-made open-source app. \
             It is not affiliated with, endorsed by, or connected to Attack Shark or its parent company.",
            "Aviso: Este é um aplicativo open-source independente feito pela comunidade. \
             Ele não tem relação, vínculo ou afiliação com a Attack Shark ou com a empresa dona da marca.",
            "Aviso: Esta es una aplicación de código abierto independiente hecha por la comunidad. \
             No está afiliada, respaldada ni vinculada con Attack Shark ni su empresa matriz.",
            "Remarque : Cette application open-source indépendante est créée par la communauté. \
             Elle n'est ni affiliée, ni approuvée, ni liée à Attack Shark ou à sa société mère.",
        )
    }
}
