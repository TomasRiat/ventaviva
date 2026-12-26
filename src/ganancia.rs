//! Ganancia real: lo facturado menos anuncios, comisiones de cobro, Impultienda y gastos fijos.
use crate::util::{Obj, lista, n, num, numero, r2, redondo, suma, texto};
use serde_json::{Value, json};

const MES: f64 = 30.4;

/// Se pueden cambiar en la pestaña Ganancia.
fn medios() -> Value {
    json!({
        "mercadopago": {"nombre": "Mercado Pago", "pct": 8, "fijo": 0, "nota": "Estimado: depende del plazo de cobro que elegiste."},
        "card": {"nombre": "Tarjeta (Mercado Pago)", "pct": 8, "fijo": 0, "nota": "Estimado: depende del plazo de cobro que elegiste."},
        "impulpay": {"nombre": "Impul Pay", "pct": 4.2, "fijo": 0.3, "nota": "Estimado: 2,7 % + US$ 0,30, más 1,5 % por tarjeta de otro país."},
        "paypal": {"nombre": "PayPal", "pct": 5.4, "fijo": 0.3, "nota": "Estimado: revisá la tarifa de tu cuenta."}
    })
}

fn costos(guardado: &Value, doc: &Value) -> Value {
    let mut m = medios();
    let o = m.as_object_mut().unwrap();
    for k in doc["metodo_dia"]
        .as_object()
        .into_iter()
        .flat_map(|x| x.keys())
    {
        o.entry(k.clone())
            .or_insert_with(|| json!({"nombre": k, "pct": 0, "fijo": 0, "nota": "Sin cargar."}));
    }
    for (k, v) in o.iter_mut() {
        if let (Some(mio), Some(v)) = (
            guardado["medios"][k.as_str()].as_object(),
            v.as_object_mut(),
        ) {
            v.extend(mio.clone());
        }
    }
    let plan = &doc["plan"];
    json!({"medios": m, "impultienda_pct": plan.get("comision").cloned().unwrap_or(json!(2)), "plan_mes": plan.get("mes").cloned().unwrap_or(json!(0)), "plan_nota": texto(plan, "nota"),
           "impuesto_meta": guardado.get("impuesto_meta").cloned().unwrap_or(json!(0)), "fijos": lista(guardado, "fijos")})
}

pub fn calcular(doc: &Value, guardado: &Value) -> Value {
    let Some(metodos) = doc["metodo_dia"].as_object().filter(|m| !m.is_empty()) else {
        return Value::Null;
    };
    let c = costos(guardado, doc);
    let todos = lista(doc, "por_dia");
    let dias = &todos[todos.len().saturating_sub(31)..];
    if dias.len() < 31 {
        return Value::Null;
    }
    let fijo_dia =
        (n(&c, "plan_mes") + suma(lista(&c, "fijos").iter().map(|x| n(x, "monto")))) / MES;
    let (imp_meta, imp_tienda) = (n(&c, "impuesto_meta"), n(&c, "impultienda_pct"));

    let tramo = |a: usize, b: usize| -> Value {
        let ds = &dias[a..b];
        let de = |k: &str| suma(ds.iter().map(|x| n(x, k)));
        let (ing, gasto) = (de("ingresos"), de("gasto"));
        let mut ms: Vec<(f64, Value)> = vec![];
        for (k, v) in metodos {
            let v = v
                .as_array()
                .map_or(&[][..], |v| &v[a.min(v.len())..b.min(v.len())]);
            let (cobros, tot) = (
                suma(v.iter().map(|x| num(x.get(0)))),
                suma(v.iter().map(|x| num(x.get(1)))),
            );
            if cobros != 0.0 {
                let m = &c["medios"][k.as_str()];
                let com = r2(tot * n(m, "pct") / 100.0 + cobros * n(m, "fijo"));
                ms.push((com, json!({"id": k, "nombre": m["nombre"], "cobros": numero(cobros), "total": numero(r2(tot)), "comision": numero(com)})));
            }
        }
        ms.sort_by(|x, y| y.0.total_cmp(&x.0));
        let partes = [
            ("gasto", gasto),
            ("impuesto_meta", gasto * imp_meta / 100.0),
            ("impultienda", ing * imp_tienda / 100.0),
            ("cobro", suma(ms.iter().map(|m| m.0))),
            ("fijos", fijo_dia * ds.len() as f64),
        ];
        let queda = r2(ing - suma(partes.iter().map(|p| p.1)));
        let mut r = Obj::new();
        r.insert("ingresos".into(), numero(r2(ing)));
        r.extend(partes.iter().map(|(k, v)| (k.to_string(), numero(r2(*v)))));
        r.insert("queda".into(), numero(queda));
        r.insert("ventas".into(), numero(de("ventas")));
        r.insert(
            "medios".into(),
            Value::Array(ms.into_iter().map(|m| m.1).collect()),
        );
        let pct = |x: f64, d: u32| {
            if ing != 0.0 {
                numero(redondo(x / ing * 100.0, d))
            } else {
                Value::Null
            }
        };
        let com = pct(r2(partes[3].1) + r2(partes[2].1), 2);
        r.insert("margen".into(), pct(queda, 1));
        r.insert("comision_pct".into(), com);
        Value::Object(r)
    };
    let con = |mut t: Value, anterior: Value| {
        t["anterior"] = anterior;
        t
    };
    let p30 = tramo(0, 30);
    let com = n(&p30, "comision_pct") / 100.0;
    let minimo = if com < 1.0 {
        numero(r2((1.0 + imp_meta / 100.0) / (1.0 - com)))
    } else {
        Value::Null
    };
    json!({"costos": c, "fijo_dia": numero(r2(fijo_dia)), "por_dia": (0..31).map(|i| tramo(i, i + 1)["queda"].clone()).collect::<Vec<_>>(), "hoy": tramo(30, 31),
           "periodos": {"7": con(tramo(23, 30), tramo(16, 23)["queda"].clone()), "30": con(p30, Value::Null)}, "roas_minimo": minimo})
}
