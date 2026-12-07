import {useEffect, useState} from "react";
import "./Main.css"
import {ProductCard} from "../product/ProductCard.tsx";

export interface Product {
    id: string,
    name: string
}

export function Main() {
    const [products, setProducts] = useState<Product[]>([]);
    const productTest: Product = {
        id: '1',
        name: 'Test product'
    }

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
                <li>
                    <ProductCard product={productTest}/>
                </li>
                {products.map(product => (
                    <li key={product.id}>
                        <ProductCard product={product}/>
                    </li>
                ))}
            </ul>
        </>
    )
}