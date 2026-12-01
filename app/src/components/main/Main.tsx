import {useEffect, useState} from "react";
import "./Main.css"

export interface Product {
    id: string,
    name: string
}

export function Main() {
    const [products, setProducts] = useState<Product[]>([]);

    const getProducts = async () => {
        const res = await fetch('http://localhost:8080/api/products');
        const data = await res.json();
        setProducts(data);
    };

    useEffect(() => {
        getProducts();
    }, [])

    return (
        <>
            <h1>Products</h1>
            <ul className="products">
                {products.map(product => (
                    <li key={product.id} className="product">
                        <div className="product__pic"></div>
                        <div className="product__description">
                            {product.name}
                        </div>
                    </li>
                ))}
            </ul>
        </>
    )
}