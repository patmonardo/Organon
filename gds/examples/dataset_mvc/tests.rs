use super::*;
const CONTACT: &str = include_str!("../../../model/examples/business-forms/contact.gdsl");

fn output_dir() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("organon-mvc-{}", uuid::Uuid::new_v4()))
}

fn check_model_schemas(dir: &Path, names: &[&str]) -> Result<()> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../model/src/schema");
    for name in names {
        let file = format!("{name}.ts");
        assert_eq!(
            fs::read_to_string(dir.join("app/graphics/schema").join(&file))?,
            fs::read_to_string(source.join(&file))?,
            "Generated schema differs from the Model SDK in {file}"
        );
    }
    Ok(())
}

#[test]
fn standalone_contact_reuses_model_graphics_and_owns_its_layout() -> Result<()> {
    let dir = output_dir();
    generate(&language()?, CONTACT, &dir, true)?;
    let folder = FrameFolder::open(&dir)?;
    assert_eq!(folder.stage_count()?, 3);
    let reference = Path::new(env!("CARGO_MANIFEST_DIR")).join("../model/workbench/app");
    let features: FeatureFrames = folder.read_concept("mf", 2)?;
    assert!(features
        .dependencies
        .above(&"Agent.Form".to_owned())
        .any(|p| p == "Agent.Zod"));
    // The example app is a build output. This test also runs on a clean checkout.
    let layout = fs::read_to_string(dir.join("app/layout.tsx"))?;
    assert!(layout.contains("Contacts · Business Forms"));
    assert!(layout.contains("./styles.css"));
    assert!(dir.join("app/styles.css").is_file());
    assert!(dir.join("prisma/schema.prisma").is_file());
    for file in ["graphics/form/form.ts", "view/form.ts"] {
        assert_eq!(
            fs::read(dir.join("app").join(file))?,
            fs::read(reference.join(file))?
        );
    }
    let graphics = Path::new(env!("CARGO_MANIFEST_DIR")).join("../model/src/graphics");
    check_model_schemas(&dir, &["shape", "form", "button", "table"])?;
    for (target, source) in [
        ("style/theme.css", "theme/theme.css"),
        ("form/record.tsx", "form/record.tsx"),
        ("button/renderer.tsx", "button/renderer.tsx"),
        ("form/renderer.tsx", "form/renderer.tsx"),
        ("form/field.tsx", "form/field.tsx"),
        ("table/renderer.tsx", "table/renderer.tsx"),
        ("search/search.tsx", "search/input.tsx"),
        ("list/pagination.tsx", "list/pages.tsx"),
    ] {
        assert_eq!(
            fs::read(dir.join("app/graphics").join(target))?,
            fs::read(graphics.join(source))?
        );
    }
    form_target::verify_installed(&dir, "MVC.TypeScript")?;
    let draft = dir.join("app/view/draft.ts");
    fs::write(&draft, "draft")?;
    assert!(form_target::verify_installed(&dir, "MVC.TypeScript")
        .unwrap_err()
        .to_string()
        .contains("draft.ts"));
    fs::remove_file(draft)?;
    fs::write(dir.join("app/data/schema/contact.ts"), "altered")?;
    assert!(form_target::verify_installed(&dir, "MVC.TypeScript").is_err());
    assert!(inspect(&dir)
        .unwrap_err()
        .to_string()
        .contains("contact.ts differs"));
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn refusal_is_persisted_and_propagates_before_any_emission() -> Result<()> {
    let dir = output_dir();
    let source = CONTACT.replace("email: string", "email: number");
    assert!(generate(&language()?, &source, &dir, true)
        .unwrap_err()
        .to_string()
        .contains("field_email.type"));
    let folder = FrameFolder::open(&dir)?;
    assert_eq!(folder.stage_count()?, 1);
    assert!(Record::from_design(&folder).is_err());
    let features: FeatureFrames = folder.read_concept("mf", 0)?;
    let status = |name: &str| {
        features
            .features
            .iter()
            .find(|f| f.name == name)
            .unwrap()
            .status
            .as_str()
    };
    assert_eq!(status("field_email"), "inappropriate");
    assert_eq!(status("plan_search"), "depends-on-refused");
    assert_eq!(status("plan_delete"), "admitted");
    assert!(!dir.join("app").exists());
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn changed_design_changes_the_emitted_type_and_plans() -> Result<()> {
    let dir = output_dir();
    let source = CONTACT
        .replace("address?:", "address:")
        .replace("max 254", "max 88")
        .replace("procedure search;", "");
    generate(&language()?, &source, &dir, true)?;
    let model = fs::read_to_string(dir.join("app/data/contact-program.ts"))?;
    let schema = fs::read_to_string(dir.join("app/data/schema/contact.ts"))?;
    let form = fs::read_to_string(dir.join("app/graphics/form/contact.ts"))?;
    assert!(schema.contains("email: z.string().max(88)"));
    assert!(form.contains("maxLength: 88"));
    assert!(!form.contains("Address (optional)"));
    assert!(!schema.contains(".default("));
    assert!(!fs::read_to_string(dir.join("prisma/schema.prisma"))?.contains("String   @default("));
    assert!(!model.contains("id: 'search'"));
    assert!(generate(&language()?, CONTACT, &dir, true).is_err());
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn no_silent_loss_of_input() -> Result<()> {
    let schema = language()?;
    for extra in [
        "unknown x;",
        "procedure list;",
        "procedure search extra;",
        "subfeature email: string as text max 12;",
    ] {
        assert!(mvc::prepare(&schema, &format!("{CONTACT}\n{extra}")).is_err());
    }
    assert!(mvc::prepare(&schema, &CONTACT.replace("procedure list;", "")).is_err());
    Ok(())
}

fn language() -> Result<Architecture> {
    let dir = output_dir();
    init(&dir, MVC)?;
    let schema = Architecture::read(&open(&dir)?)?;
    fs::remove_dir_all(dir)?;
    Ok(schema)
}

#[test]
fn a_read_only_directory_is_a_valid_program_without_the_editor_capabilities() -> Result<()> {
    let schema = language()?;
    let dir = output_dir();
    generate(&schema, include_str!("directory.gdsl"), &dir, false)?;
    let folder = open(&dir)?;
    assert_eq!(folder.stage_count()?, 2);
    let record = Record::from_design(&folder)?;
    assert_eq!(record.concept, "Depot");
    assert_eq!(record.plans, ["list", "search"]);
    assert_eq!(record.shape().optional_fields, ["manager"]);
    assert_eq!(record.shape().validation_rules["manager"], "email");
    assert!(
        typescript::render(&record, &schema.components, typescript::Target::Standalone)
            .unwrap_err()
            .contains("requires create")
    );
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn the_same_program_is_judged_under_the_saved_language() -> Result<()> {
    let source = include_str!("directory.gdsl");
    let test = |schema: &Architecture| -> Result<bool> {
        let frame = mvc::prepare(schema, source)?;
        let stage = OculusHandle::new().sml(&frame, &PlanEnv::new(), EvalMode::Fit)?;
        Ok(stage.admission().is_admitted("plan_search"))
    };
    let schema = language()?;
    assert!(test(&schema)?);
    let narrower = Architecture::parse(&MVC.replace("procedure search;", ""))?;
    assert!(!test(&narrower)?);
    Ok(())
}

#[test]
fn the_saved_architecture_selects_outputs_and_providers() -> Result<()> {
    let source = MVC
        .replace("derive Agent.Context = Agent.Record;", "")
        .replace(
            "Agent.Form = Agent.Zod;",
            "Agent.Form = Agent.Zod Agent.Record;",
        );
    let language_dir = output_dir();
    init(&language_dir, &source)?;
    let design = Architecture::read(&open(&language_dir)?)?;
    let dir = output_dir();
    generate(&design, CONTACT, &dir, true)?;
    assert!(dir.join("app/data/schema/contact.ts").exists());
    assert!(!dir.join("app/context/route.ts").exists());
    let features: FeatureFrames = open(&dir)?.read_concept("mf", 2)?;
    assert!(features
        .dependencies
        .above(&"Agent.Form".to_owned())
        .any(|p| p == "Agent.Record"));
    fs::remove_dir_all(dir)?;
    fs::remove_dir_all(language_dir)?;
    Ok(())
}

#[test]
fn broken_architecture_cannot_produce_a_dashboard() {
    for source in [
        MVC.replace("derive Agent.Zod = Kernel.Form;", ""),
        MVC.replace(
            "Agent.View = Agent.Form Agent.Table",
            "Agent.View = Agent.Form",
        ),
        MVC.replace(
            "Agent.Form = Agent.Zod",
            "Agent.Form = Agent.Zod Agent.View",
        ),
        MVC.replace("Agent.Context", "Agent.Mystery"),
        format!("{MVC}\nderive Agent.Context = Agent.Record;"),
    ] {
        assert!(Architecture::parse(&source).is_err());
    }
}

const DASHBOARD: &str = include_str!("../../../model/examples/business-dashboard/dashboard.gdsl");

// The complete dependency graph exceeds libtest's small debug thread stack.
// Match the Linux CLI stack for the three full Dashboard studies.
fn compose_dashboard(source: &str, dir: &Path) -> Result<()> {
    std::thread::scope(|scope| -> Result<()> {
        let worker = std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn_scoped(scope, || {
                language()
                    .and_then(|language| dashboard::compose(&language, CONTACT, source, dir))
                    .map_err(|error| error.to_string())
            })?;
        worker
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))?;
        Ok(())
    })
}

#[test]
fn business_dashboard_preserves_relationships_and_authored_controls() -> Result<()> {
    let dir = output_dir();
    compose_dashboard(DASHBOARD, &dir)?;
    check_model_schemas(
        &dir,
        &["shape", "form", "button", "table", "link", "list", "image"],
    )?;
    let folder = open(&dir)?;
    assert_eq!(folder.stage_count()?, 4);
    assert!(dir.join("app/layout.tsx").is_file());
    assert!(!dir.join("app/styles.css").exists());
    for (stage, consumer, provider) in [
        (2, "Invoice_customerId", "Customer"),
        (2, "Overview", "Revenue"),
        (2, "Invoice_search", "Customer_email"),
        (2, "Invoice_search", "Invoice_customerId"),
        (2, "Revenue_monthly", "Revenue_expenses"),
        (2, "Business", "Contact"),
        (2, "Gallery", "dashboard_gdsl"),
        (3, "Agent.Gallery", "Agent.Form"),
        (3, "Agent.Gallery", "Agent.Table"),
        (3, "Agent.Gallery", "Agent.Navigation"),
        (3, "Agent.Business", "Agent.Record"),
        (3, "Agent.Invoices", "Agent.Business"),
        (3, "Agent.Study", "Agent.Business"),
        (3, "Agent.Invoices", "Agent.Customers"),
        (3, "Agent.Navigation", "Agent.Overview"),
    ] {
        let f: FeatureFrames = folder.read_concept("mf", stage)?;
        assert!(
            f.dependencies
                .above(&consumer.to_string())
                .any(|p| p == provider),
            "{consumer} should depend on {provider}"
        );
    }
    let schema = fs::read_to_string(dir.join("prisma/schema.prisma"))?;
    assert!(schema.contains("onDelete: Restrict") && !schema.contains("model User"));
    assert!(dir
        .join("app/(controller)/contacts/trace/context/route.ts")
        .is_file());
    assert_eq!(
        fs::read_to_string(dir.join("app/graphics/form/invoice.ts"))?,
        include_str!("../../../model/workbench/app/graphics/form/invoice.ts")
    );
    // Business crosses an Appearance boundary. Check its actual value.
    let admitted = folder.read_appearance(2)?;
    let rows = Rows::of("MVC", "business", &admitted);
    let expected: serde_json::Value = serde_json::from_str(&rows.text("Business")?[0])?;
    let installed: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("app/data/business.json"))?)?;
    assert_eq!(installed, expected);
    let gallery: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("app/data/gallery.json"))?)?;
    for (id, path, original) in [
        (
            "List",
            "list/list.tsx",
            include_str!("../../../model/src/graphics/list/interactive.tsx"),
        ),
        (
            "Link",
            "list/link.tsx",
            include_str!("../../../model/src/graphics/list/link.tsx"),
        ),
    ] {
        let entry = gallery["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["id"] == id)
            .unwrap();
        assert_eq!(entry["provider"], "Agent.Navigation");
        let path = format!("app/graphics/{path}");
        assert!(entry["sources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["path"] == path));
        assert_eq!(fs::read_to_string(dir.join(path))?, original);
    }
    for entry in gallery["entries"].as_array().unwrap() {
        for source in entry["sources"].as_array().unwrap() {
            let path = source["path"].as_str().unwrap();
            assert!(path.starts_with("app/graphics/"));
            assert_eq!(source["text"], fs::read_to_string(dir.join(path))?);
        }
    }
    assert!(dir
        .join("app/(controller)/dashboard/components/page.tsx")
        .exists());
    form_target::verify_installed(&dir, "MVC.Application")?;
    for route in ["contacts", "customers", "invoices", "revenue"] {
        for path in [
            "design/page.tsx",
            "trace/page.tsx",
            "schema/route.ts",
            "trace/context/route.ts",
        ] {
            assert!(dir
                .join(format!("app/(controller)/{route}/{path}"))
                .is_file());
        }
    }
    fs::write(dir.join("app/view/customer.ts"), "draft")?;
    assert!(form_target::verify_installed(&dir, "MVC.Application").is_err());
    assert!(inspect(&dir)
        .unwrap_err()
        .to_string()
        .contains("customer.ts differs"));
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn dashboard_changes_are_driven_by_gdsl() -> Result<()> {
    let dir = output_dir();
    let source = DASHBOARD
        .replace("procedure delete;", "")
        .replace("list 10", "list 4")
        .replace("max 120", "max 48")
        .replace("Invoice limit 5", "Invoice limit 3")
        .replace("Totals Revenue Latest", "Latest Totals")
        .replace(
            "search customer.name customer.email status amount",
            "search amount",
        )
        .replace("monthly 12", "monthly 6")
        .replace(
            "derive Agent.Study = Agent.Business Agent.Context Agent.Navigation;",
            "",
        )
        .replace(
            "derive Agent.Gallery = Gallery Agent.Navigation Agent.Form Agent.Table Agent.Overview Agent.Revenue;",
            "",
        )
        .replace("by name asc", "by email desc")
        .replace(
            "Overview Contact Customer Invoice",
            "Overview Invoice Contact Customer",
        );
    compose_dashboard(&source, &dir)?;
    let read = |path: &str| fs::read_to_string(dir.join("app").join(path));
    for id in ["customer", "invoice"] {
        assert!(!dir
            .join(format!("app/(controller)/{id}s/actions/delete.tsx"))
            .exists());
        assert!(!dir
            .join(format!("app/(controller)/{id}s/[id]/delete/page.tsx"))
            .exists());
        assert!(!read(&format!("model/{id}.ts"))?.contains("static async delete"));
        assert!(!read(&format!("controller/{id}.tsx"))?.contains("static async delete"));
        assert!(!read(&format!("graphics/table/{id}.tsx"))?.contains("delete"));
    }
    let spec: serde_json::Value = serde_json::from_str(&read("data/business.json")?)?;
    let plans = spec["plans"].as_array().unwrap();
    let find = |model: &str, id: &str| {
        plans
            .iter()
            .find(|p| p["modelId"] == model && p["id"] == id)
            .unwrap()
    };
    assert!(plans.iter().all(|p| p["id"] != "delete"));
    assert!(!dir.join("app/(controller)/contacts/trace").exists());
    assert!(!read("graphics/list/navlinks.tsx")?.contains("/dashboard/design"));
    assert!(!read("graphics/list/navlinks.tsx")?.contains("/dashboard/components"));
    assert!(!dir.join("app/(controller)/dashboard/components").exists());
    assert!(!dir.join("app/data/gallery.json").exists());
    assert!(dir.join("app/(controller)/revenue/page.tsx").is_file());
    assert_eq!(find("customer", "list")["pageSize"], 4);
    assert_eq!(
        find("customer", "list")["orderBy"],
        json!({"featureId":"email", "direction":"desc"})
    );
    assert_eq!(find("invoice", "search")["featureIds"], json!(["amount"]));
    assert_eq!(find("invoice", "latest")["limit"], 3);
    assert_eq!(find("revenue", "monthly")["limit"], 6);
    assert!(read("controller/customer.tsx")?.contains("requirePlan('customer', 'list').pageSize"));
    assert!(read("model/invoice.ts")?.contains("requirePlan('invoice', 'latest').limit"));
    assert!(read("graphics/form/customer.ts")?.contains("maxLength: 48"));
    assert!(read("data/schema/customer.ts")?.contains("trim().max(48)"));
    let overview = read("(controller)/dashboard/page.tsx")?;
    assert!(!overview.contains("RevenueController.displayChart"));
    assert!(
        overview.find("InvoiceController.latestInvoices")
            < overview.find("DashboardController.displayCards")
    );
    let nav = read("graphics/list/navlinks.tsx")?;
    assert!(nav.find("/invoices") < nav.find("/contacts"));
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn dashboard_refuses_incompatible_invoice_before_emission() -> Result<()> {
    let dir = output_dir();
    let source = DASHBOARD.replace("customerId: Customer", "customerId: Contact");
    let error = compose_dashboard(&source, &dir).unwrap_err();
    assert!(error.to_string().contains("Invoice_customerId"));
    let folder = open(&dir)?;
    let f: FeatureFrames = folder.read_concept("mf", 2)?;
    assert!(f
        .features
        .iter()
        .any(|f| f.name == "Invoice" && f.status == "depends-on-refused"));
    assert!(!dir.join("app").exists());
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn business_plans_reject_undeclared_access_before_emission() -> Result<()> {
    for (from, to) in [
        ("search name email", "search name name"),
        ("search customer.name", "search contact.name"),
        ("by date desc", "by customer.name desc"),
        ("procedure monthly 12;", "procedure edit;"),
        ("procedure monthly 12;", ""),
        (
            "derive Agent.Business = Business Agent.Record Agent.Context;",
            "",
        ),
    ] {
        let dir = output_dir();
        assert!(
            compose_dashboard(&DASHBOARD.replace(from, to), &dir).is_err(),
            "{to}"
        );
        assert!(!dir.join("app").exists());
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

#[test]
fn gallery_selection_is_ordered_and_checks_component_names() -> Result<()> {
    let select = |items: &str| {
        DASHBOARD.replace(
            "Button Card List Link ContactForm RevenueChart ContactTable",
            items,
        )
    };
    let dir = output_dir();
    compose_dashboard(&select("Link ContactForm List Button"), &dir)?;
    let gallery: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("app/data/gallery.json"))?)?;
    let ids: Vec<_> = gallery["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["Link", "ContactForm", "List", "Button"]);
    fs::remove_dir_all(dir)?;
    for invalid in ["Card Card", "Card Unknown", ""] {
        let dir = output_dir();
        assert!(compose_dashboard(&select(invalid), &dir).is_err());
        assert!(!dir.join("app").exists());
        if dir.exists() {
            fs::remove_dir_all(dir)?;
        }
    }
    Ok(())
}
